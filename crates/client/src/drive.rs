//! **`client --drive FILE`** (item 5389, `docs/CLIENT_INPUT.md` §78): a
//! window's session with no window. FILE is a list of the events a window
//! delivers, steps of its clock, and stills' names; each event enters
//! [`App::deliver`], the function `window_event` hands every event of
//! winit's to, and each still is [`App::compose`], the frame the window's
//! present draws, read back. No display, no grant, no hand.
//!
//! The night row of 2026-12-18 looked at the client for a person and
//! could give no order: the binary's still is an idle game's, the tests'
//! driver draws nothing, and a real window wants a pointer. This is the
//! hand it lacked.
//!
//! The grammar is §78.1's, one act a line:
//!
//! ```text
//! # a comment: a line whose first character is `#`
//! key K [C]          K down, then up. K is a name (Enter, Escape, Space, Tab,
//!                    Backspace, Delete, Insert, Home, End, PageUp, PageDown,
//!                    Up, Down, Left, Right, F1 to F12, Shift, Control, Alt)
//!                    or one character; C is the key's character without its
//!                    modifiers (`key > .`), K's own in lower case when left out
//! down K [C]         K down               up K [C]        K up
//! mods [shift] [ctrl] [alt]               the modifiers held from here on
//! move X Y           the pointer to a pixel
//! press B            B down: left, right or middle        release B   B up
//! click B X Y        move, press, release
//! drag B X0 Y0 X1 Y1 move, press, eight moves along the line, release
//! wheel N            N lines of the wheel, signed
//! resize W H         the window's inner size
//! focus on|off       enter              leave             (the pointer)
//! tick MS            the clock on by MS ms, a present each 16 ms
//! resign             the seat's player's `resign` order, issued as a key's
//!                    is; the end window opens once a frame has stepped
//! still NAME         a present at the clock as it stands, and its frame
//!                    written as NAME.bmp
//! where              print what stands where (the page's rows, the units,
//!                    the buildings, the bar's cells, the menu's buttons):
//!                    the pixels a drive's author needs; delivers nothing
//! ```

use super::*;
use winit::keyboard::{ModifiersState, SmolStr};

/// A `tick` line presents every this many milliseconds: a 60 Hz display.
pub const PRESENT_MS: u64 = 16;
/// The moves a `drag` line delivers between its press and its release.
pub const DRAG_MOVES: i32 = 8;

/// One act of a drive.
#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    /// An event the window delivers.
    Event(Delivered),
    /// The wall clock on by this many milliseconds, a present each
    /// [`PRESENT_MS`] and one on the last.
    Tick(u64),
    /// A present, and its frame written under this name.
    Still(String),
    /// The seat's player's `resign`, an order like a key's.
    Resign,
    /// What stands where, printed.
    Where,
}

/// A key by a drive's name for it.
fn key_of(name: &str) -> Result<Key, String> {
    use NamedKey::*;
    let named = match name {
        "Enter" => Enter,
        "Escape" => Escape,
        "Space" => Space,
        "Tab" => Tab,
        "Backspace" => Backspace,
        "Delete" => Delete,
        "Insert" => Insert,
        "Home" => Home,
        "End" => End,
        "PageUp" => PageUp,
        "PageDown" => PageDown,
        "Up" => ArrowUp,
        "Down" => ArrowDown,
        "Left" => ArrowLeft,
        "Right" => ArrowRight,
        "F1" => F1,
        "F2" => F2,
        "F3" => F3,
        "F4" => F4,
        "F5" => F5,
        "F6" => F6,
        "F7" => F7,
        "F8" => F8,
        "F9" => F9,
        "F10" => F10,
        "F11" => F11,
        "F12" => F12,
        "Shift" => Shift,
        "Control" => Control,
        "Alt" => Alt,
        _ => {
            let mut c = name.chars();
            return match (c.next(), c.next()) {
                (Some(_), None) => Ok(Key::Character(SmolStr::new(name))),
                _ => Err(format!("no key named {name}")),
            };
        }
    };
    Ok(Key::Named(named))
}

/// A key event of `fields` (`K [C]`), down or up.
fn key_event(fields: &[&str], down: bool) -> Result<Delivered, String> {
    let (name, bare) = match fields {
        [k] => (*k, None),
        [k, c] => {
            let mut cs = c.chars();
            match (cs.next(), cs.next()) {
                (Some(ch), None) => (*k, Some(ch)),
                _ => {
                    return Err(format!(
                        "the key without its modifiers is one character, not {c}"
                    ));
                }
            }
        }
        _ => return Err("a key line is `K [C]`".into()),
    };
    // `Numpad4`: the keypad's digit, its character as the key;
    // `NumpadDecimal`, its `.`.
    let pad = name.strip_prefix("Numpad").and_then(|d| match d {
        "Decimal" => Some(crate::PAD_POINT),
        _ => d.parse::<u8>().ok().filter(|d| *d < 10),
    });
    let key = match pad {
        Some(crate::PAD_POINT) => Key::Character(SmolStr::new(".")),
        Some(d) => Key::Character(SmolStr::new(d.to_string())),
        None => key_of(name)?,
    };
    let bare = bare.or(match &key {
        Key::Character(c) => c.chars().next().map(|c| c.to_ascii_lowercase()),
        _ => None,
    });
    Ok(Delivered::Key {
        key,
        bare,
        pad,
        down,
    })
}

fn button_of(name: &str) -> Result<MouseButton, String> {
    match name {
        "left" => Ok(MouseButton::Left),
        "right" => Ok(MouseButton::Right),
        "middle" => Ok(MouseButton::Middle),
        _ => Err(format!("no button named {name} (left, right, middle)")),
    }
}

fn number<T: std::str::FromStr>(field: &str) -> Result<T, String> {
    field.parse().map_err(|_| format!("not a number: {field}"))
}

fn moved(x: i32, y: i32) -> Act {
    Act::Event(Delivered::Moved(f64::from(x), f64::from(y)))
}

/// **One line as its acts** (§78.1): empty for a blank line or a comment.
pub fn line(text: &str) -> Result<Vec<Act>, String> {
    let text = text.trim();
    if text.is_empty() || text.starts_with('#') {
        return Ok(Vec::new());
    }
    let fields: Vec<&str> = text.split_whitespace().collect();
    let ev = Act::Event;
    Ok(match (fields[0], &fields[1..]) {
        ("key", rest) => vec![ev(key_event(rest, true)?), ev(key_event(rest, false)?)],
        ("down", rest) => vec![ev(key_event(rest, true)?)],
        ("up", rest) => vec![ev(key_event(rest, false)?)],
        ("mods", rest) => {
            let mut m = ModifiersState::empty();
            for f in rest {
                m |= match *f {
                    "shift" => ModifiersState::SHIFT,
                    "ctrl" => ModifiersState::CONTROL,
                    "alt" => ModifiersState::ALT,
                    _ => return Err(format!("no modifier named {f} (shift, ctrl, alt)")),
                };
            }
            vec![ev(Delivered::Modifiers(m))]
        }
        ("move", [x, y]) => vec![moved(number(x)?, number(y)?)],
        ("press", [b]) => vec![ev(Delivered::Mouse(button_of(b)?, true))],
        ("release", [b]) => vec![ev(Delivered::Mouse(button_of(b)?, false))],
        ("click", [b, x, y]) => {
            let b = button_of(b)?;
            vec![
                moved(number(x)?, number(y)?),
                ev(Delivered::Mouse(b, true)),
                ev(Delivered::Mouse(b, false)),
            ]
        }
        ("drag", [b, x0, y0, x1, y1]) => {
            let b = button_of(b)?;
            let (x0, y0, x1, y1): (i32, i32, i32, i32) =
                (number(x0)?, number(y0)?, number(x1)?, number(y1)?);
            let mut acts = vec![moved(x0, y0), ev(Delivered::Mouse(b, true))];
            for k in 1..=DRAG_MOVES {
                acts.push(moved(
                    x0 + (x1 - x0) * k / DRAG_MOVES,
                    y0 + (y1 - y0) * k / DRAG_MOVES,
                ));
            }
            acts.push(ev(Delivered::Mouse(b, false)));
            acts
        }
        ("wheel", [n]) => vec![ev(Delivered::Wheel(MouseScrollDelta::LineDelta(
            0.0,
            number(n)?,
        )))],
        ("resize", [w, h]) => vec![ev(Delivered::Resized(number(w)?, number(h)?))],
        ("focus", ["on"]) => vec![ev(Delivered::Focused(true))],
        ("focus", ["off"]) => vec![ev(Delivered::Focused(false))],
        ("enter", []) => vec![ev(Delivered::CursorEntered)],
        ("leave", []) => vec![ev(Delivered::CursorLeft)],
        ("tick", [ms]) => vec![Act::Tick(number(ms)?)],
        ("still", [name]) => {
            let plain = !name.is_empty()
                && name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
                && !name.starts_with('.');
            if !plain {
                return Err(format!(
                    "a still's name is letters, digits, `-`, `_` and `.`, not {name}"
                ));
            }
            vec![Act::Still((*name).to_string())]
        }
        ("resign", []) => vec![Act::Resign],
        ("where", []) => vec![Act::Where],
        _ => return Err(format!("no such line: {text}")),
    })
}

/// **A drive read whole** before any of it runs: each line's number (from
/// 1), its text and its acts; the first line that does not parse refuses
/// the file.
pub fn parse(text: &str) -> Result<Vec<(usize, String, Vec<Act>)>, String> {
    text.lines()
        .enumerate()
        .map(|(i, l)| {
            line(l)
                .map(|acts| (i + 1, l.trim().to_string(), acts))
                .map_err(|e| format!("line {}: {e}", i + 1))
        })
        .filter(|r| r.as_ref().map_or(true, |(_, _, acts)| !acts.is_empty()))
        .collect()
}

/// **The client seated for a drive**: the device a window would hold, on
/// no surface, the minimap laid on it as `resumed` lays it, `--size` for
/// the window's inner size and a clock at 0 ms.
pub fn seat(app: &mut App) -> Result<(), String> {
    let gpu = gpu::Gpu::new(&app.instance, None, wgpu::TextureFormat::Rgba8Unorm)?;
    lay_minimap(&mut app.world, &gpu);
    app.off = Some(gpu);
    app.bare = Some(Bare {
        size: (app.args.size.0 as i32, app.args.size.1 as i32),
        ms: 0,
    });
    Ok(())
}

/// The clock on by `ms`, a present each [`PRESENT_MS`] and on the last.
fn tick(app: &mut App, ms: u64) {
    let mut now = app.now_ms();
    let end = now + ms;
    while now < end {
        now = (now + PRESENT_MS).min(end);
        if let Some(b) = &mut app.bare {
            b.ms = now;
        }
        app.deliver(Delivered::Redraw);
    }
}

/// **A still**: a present at the clock as it stands, its frame composed
/// as the window's is and read back; the RGBA rows and their size.
pub fn frame(app: &mut App) -> Result<(Vec<u8>, (u32, u32)), String> {
    app.deliver(Delivered::Redraw);
    let (w, h) = app.size().ok_or("no size: the client is not seated")?;
    let size = (w.max(1) as u32, h.max(1) as u32);
    let gpu = app
        .off
        .take()
        .ok_or("no device: the client is not seated")?;
    let rgba = app.compose(&gpu, None, size);
    app.off = Some(gpu);
    let rgba = rgba.ok_or("the frame did not read back")?;
    if rgba.len() != (size.0 * size.1 * 4) as usize {
        return Err(format!(
            "the frame read back {} bytes for {}x{}",
            rgba.len(),
            size.0,
            size.1
        ));
    }
    Ok((rgba, size))
}

/// What the client holds, in one line: a still's caption and a line's
/// echo.
fn state(app: &App) -> String {
    let what = if app.page.is_some() {
        "page".to_string()
    } else {
        format!(
            "frame {}{}{}{}{}",
            app.world.runner.frame(),
            if app.input.paused { " paused" } else { "" },
            if app.options.open {
                " options"
            } else if app.tips.open {
                " tips"
            } else if app.input.menu {
                " menu"
            } else {
                ""
            },
            if app.diplomacy.open { " diplomacy" } else { "" },
            if app.end.open { " end" } else { "" },
        )
    };
    let size = app.size().unwrap_or((0, 0));
    format!(
        "{what}, {}x{} at {} ms, pointer ({}, {}) cursor {}, camera ({:.0}, {:.0}) distance {:.0}, \
         selection {:?}",
        size.0,
        size.1,
        app.now_ms(),
        app.cursor.0,
        app.cursor.1,
        app.pointer_number(),
        app.camera.loc_x,
        app.camera.loc_y,
        app.camera.parallel_distance,
        app.input
            .selection
            .iter()
            .map(|o| (o.who, o.o))
            .collect::<Vec<_>>(),
    )
}

/// **What stands where** (`where`): the pixels a drive's author needs,
/// read off what the window would draw. On the page, each line's row at
/// its middle; in a game, the end window's buttons and the menu's while
/// each is up, the bar's cells, and every unit and building on the screen.
pub fn whereabouts(app: &App) -> Vec<String> {
    let mut out = vec![state(app)];
    let Some(size) = app.size() else {
        return out;
    };
    if let Some(page) = &app.page {
        let scale = 2;
        let room = lobby::room(size.1);
        let lh = overlay::line_height(scale);
        for (i, text) in page.lines(room).iter().enumerate() {
            let y = 8 + 2 * scale + i as i32 * lh + lh / 2;
            out.push(format!("page line {i} at y {y}: {text}"));
        }
        out.push(format!(
            "page: {} rows, {room} shown, the cursor on row {}",
            page.rows().len(),
            page.row
        ));
        return out;
    }
    if app.end.open {
        for (b, r) in endwin::buttons(size) {
            out.push(format!(
                "end button at ({}, {}): {}{}",
                r.x + r.w / 2,
                r.y + r.h / 2,
                b.title(),
                if app.end.focus == Some(b) {
                    " (the focus)"
                } else {
                    ""
                }
            ));
        }
    }
    if app.options.open {
        for (spot, r) in app.options.spots(size) {
            let value = match spot {
                optionswin::Spot::Control(n) => format!(" = {}", app.options.controls[n].value),
                _ => String::new(),
            };
            out.push(format!(
                "options at ({}, {}): {}{value}",
                r.x + r.w / 2,
                r.y + r.h / 2,
                app.options.words(spot),
            ));
        }
    }
    if app.tips.open {
        let t = &app.tips;
        for (spot, words, r) in t.spots(size) {
            let value = match spot {
                tipwin::Spot::Show => format!(" = {}", i32::from(t.checked)),
                _ => String::new(),
            };
            out.push(format!(
                "tip {} at ({}, {}): {words}{value}",
                t.index,
                r.x + r.w / 2,
                r.y + r.h / 2,
            ));
        }
    }
    if app.input.menu {
        for (item, r) in app.game_menu.buttons(size) {
            out.push(format!(
                "menu button at ({}, {}): item {} {}{}",
                r.x + r.w / 2,
                r.y + r.h / 2,
                item.id(),
                app.game_menu.words.item(item),
                if app.game_menu.focused() == Some(item) {
                    " (the focus)"
                } else {
                    ""
                }
            ));
        }
    }
    let who = app.input.player;
    let cells = frame::laid_cells(&app.world, &app.input, size);
    for c in &cells {
        out.push(format!(
            "bar cell at ({}, {}): option {} type {} disable {} grid {:?}",
            c.rect.x + c.rect.w / 2,
            c.rect.y + c.rect.h / 2,
            c.slot.option,
            c.slot.ty,
            c.slot.disable,
            c.slot.grid
        ));
    }
    for b in hud::menu(&app.input, size) {
        out.push(format!(
            "plain button at ({}, {}): key {:?} type {}",
            b.rect.x + b.rect.w / 2,
            b.rect.y + b.rect.h / 2,
            b.key,
            b.ty
        ));
    }
    let scene = app.world.runner.scene(Some(who));
    let m = app.camera.to_screen_matrix();
    let on = |x: i32, y: i32, z: i32| {
        let a = render::camera::world_to_screen(&m, &pinned_screen(), x, y, z, Some(size));
        (!a.off_screen && (0..size.0).contains(&a.x) && (0..size.1).contains(&a.y))
            .then_some((a.x, a.y))
    };
    let name = |names: &[String], ty: Option<usize>| {
        ty.and_then(|t| names.get(t).cloned())
            .unwrap_or_else(|| "?".into())
    };
    for u in scene.units.iter().filter(|u| u.health > 0) {
        if let Some((x, y)) = on(u.pos.x, u.pos.y, u.z) {
            out.push(format!(
                "unit {}/{} of slot {} at ({x}, {y}): {}",
                u.id.who,
                u.id.o,
                u.owner,
                name(&app.world.names.units, u.ty)
            ));
        }
    }
    for b in &scene.buildings {
        if let Some((x, y)) = on(b.pos.x, b.pos.y, b.z) {
            out.push(format!(
                "building {}/{} of slot {} at ({x}, {y}): {}{}",
                b.id.who,
                b.id.o,
                b.owner,
                name(&app.world.names.builds, b.ty),
                if b.active { "" } else { " (a site)" }
            ));
        }
    }
    out
}

/// **A drive run** on a seated client: `text`'s lines in order, each
/// echoed as `DRIVE <line> <text>` before its acts so that what the client
/// prints (`ORDER`, `LOBBY`, `SAVED`) follows the line that caused it, and
/// each still written as `<out>/<name>.bmp` with a `STILL` line. Stops
/// where the window would close. The stills written, in order.
pub fn run(app: &mut App, text: &str, out: &Path) -> Result<Vec<PathBuf>, String> {
    let lines = parse(text)?;
    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let mut stills = Vec::new();
    for (n, text, acts) in lines {
        println!("DRIVE {n} {text}");
        for act in acts {
            match act {
                Act::Event(ev) => app.deliver(ev),
                Act::Tick(ms) => tick(app, ms),
                Act::Still(name) => {
                    let (rgba, size) = frame(app).map_err(|e| format!("line {n}: {e}"))?;
                    let path = out.join(format!("{name}.bmp"));
                    std::fs::write(&path, gpu::bmp(&rgba, size))
                        .map_err(|e| format!("{}: {e}", path.display()))?;
                    println!("STILL {}: {}", path.display(), state(app));
                    stills.push(path);
                }
                Act::Resign => {
                    if app.page.is_some() {
                        return Err(format!("line {n}: no game to resign, the page is up"));
                    }
                    let play = i32::from(app.input.play);
                    let order = rondata::commands::Command::Resign { play };
                    let frame = app.world.runner.frame() as i32;
                    app.issue_minted((frame, play, vec![order]));
                }
                Act::Where => {
                    for l in whereabouts(app) {
                        println!("WHERE {l}");
                    }
                }
            }
            if app.quit {
                println!("DRIVE {n} closes the window");
                return Ok(stills);
            }
        }
    }
    Ok(stills)
}

/// **`--drive FILE`**, as `main` runs it: the client seated, FILE's lines
/// run, the stills under `--drive-out` (else beside FILE), and the game's
/// recording settled as the window's exit settles it. The stills' count.
pub fn run_file(mut app: App, file: &Path) -> Result<usize, String> {
    let text = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
    let out = app.args.drive_out.clone().unwrap_or_else(|| {
        file.parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
    });
    seat(&mut app)?;
    let stills = run(&mut app, &text, &out)?;
    // The window's exit: the game's own file and `--record`'s.
    let note = app.close_recording();
    println!("drive: {}", state(&app));
    if app.record_failed {
        return Err(note.unwrap_or_default());
    }
    Ok(stills.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::driven::{Driver, named};

    /// A directory of this test's own, empty.
    fn scratch(tag: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("attrition-5389-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).expect("a scratch directory");
        p
    }

    /// FNV-1a over `bytes`, 64 bits: a still's bytes as one number.
    fn fnv(bytes: &[u8]) -> u64 {
        bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| {
            (h ^ u64::from(*b)).wrapping_mul(0x0000_0100_0000_01b3)
        })
    }

    /// **The grammar** (§78.1): each line is the events it names, a line
    /// that names none is refused with its number, and nothing of a file
    /// runs before the whole of it parses.
    #[test]
    fn a_line_is_the_window_s_events() {
        use Delivered::*;
        let ev = |l: &str| line(l).unwrap_or_else(|e| panic!("{l}: {e}"));
        assert_eq!(ev("# a comment"), []);
        assert_eq!(ev("   "), []);
        let up = |down| {
            Act::Event(Key {
                key: named(NamedKey::ArrowUp),
                bare: None,
                pad: None,
                down,
            })
        };
        assert_eq!(ev("key Up"), [up(true), up(false)]);
        assert_eq!(
            ev("down > ."),
            [Act::Event(Key {
                key: winit::keyboard::Key::Character(SmolStr::new(">")),
                bare: Some('.'),
                pad: None,
                down: true,
            })]
        );
        assert_eq!(
            ev("up A"),
            [Act::Event(Key {
                key: winit::keyboard::Key::Character(SmolStr::new("A")),
                bare: Some('a'),
                pad: None,
                down: false,
            })]
        );
        assert_eq!(
            ev("down Numpad4"),
            [Act::Event(Key {
                key: winit::keyboard::Key::Character(SmolStr::new("4")),
                bare: Some('4'),
                pad: Some(4),
                down: true,
            })]
        );
        assert_eq!(
            ev("mods shift alt"),
            [Act::Event(Modifiers(
                ModifiersState::SHIFT | ModifiersState::ALT
            ))]
        );
        assert_eq!(ev("mods"), [Act::Event(Modifiers(ModifiersState::empty()))]);
        assert_eq!(
            ev("click right 10 20"),
            [
                Act::Event(Moved(10.0, 20.0)),
                Act::Event(Mouse(MouseButton::Right, true)),
                Act::Event(Mouse(MouseButton::Right, false)),
            ]
        );
        let drag = ev("drag left 0 0 80 160");
        assert_eq!(drag.len(), 3 + DRAG_MOVES as usize);
        assert_eq!(drag[2], Act::Event(Moved(10.0, 20.0)));
        assert_eq!(drag[9], Act::Event(Moved(80.0, 160.0)));
        assert_eq!(drag[10], Act::Event(Mouse(MouseButton::Left, false)));
        assert_eq!(
            ev("wheel -2"),
            [Act::Event(Wheel(MouseScrollDelta::LineDelta(0.0, -2.0)))]
        );
        assert_eq!(ev("resize 1280 720"), [Act::Event(Resized(1280, 720))]);
        assert_eq!(ev("focus off"), [Act::Event(Focused(false))]);
        assert_eq!(ev("leave"), [Act::Event(CursorLeft)]);
        assert_eq!(ev("tick 250"), [Act::Tick(250)]);
        assert_eq!(ev("still a-1.b"), [Act::Still("a-1.b".into())]);
        assert_eq!(ev("resign"), [Act::Resign]);
        assert_eq!(ev("where"), [Act::Where]);
        for bad in [
            "clack left 1 2",
            "click left 1",
            "click thumb 1 2",
            "key NoSuchKey",
            "key a bc",
            "mods hyper",
            "still ../x",
            "still .x",
            "tick soon",
            "move 1 2 3",
            "resign 1",
        ] {
            assert!(line(bad).is_err(), "`{bad}` parsed");
        }
        let e = parse("key Up\n\n# fine\nclack\nstill a\n").unwrap_err();
        assert!(e.starts_with("line 4:"), "{e}");
        let ok = parse("key Up\n\n# fine\nstill a\n").unwrap();
        assert_eq!(
            ok.iter().map(|(n, ..)| *n).collect::<Vec<_>>(),
            [1, 4],
            "a line keeps its number in the file"
        );
    }

    /// The three events of [`a_drive_of_three_events_is_held_to_its_stills`]
    /// and a still after each: Up on the opening page wraps to Start, Enter
    /// starts the game, a press on the middle of the screen selects.
    const THREE: &str =
        "key Up\nstill page\nkey Enter\nstill game\nclick left 960 437\nstill picked\n";

    /// The page's still after `key Up`, as FNV-1a of its file: the lobby's
    /// rows with the cursor on Start, in the overlay's font on an empty
    /// frame. It moves when the page's text or font does: it was
    /// `0xc3d4d3646a8473f4` until the page's mend (§78.6) drew every row
    /// and reworded its last two lines.
    // Re-pinned at the merge of 2026-12-19: item 5388 ties the page's two age
    // rows as the original's does, and the same lobby's end age reads
    // "Information Age" where it read "Early Info Age" (0xeadd_1b2c_dcc8_b228
    // on the branch that first pinned it). The still was read before the pin.
    const PAGE_ON_START: u64 = 0x89c4_e788_3b04_25c4;

    /// One run of [`THREE`]: each still's file bytes.
    fn three(tag: &str, text: &str) -> Option<Vec<Vec<u8>>> {
        let mut d = Driver::page()?;
        seat(&mut d.app).expect("a device for the stills");
        let out = scratch(tag);
        let stills = run(&mut d.app, text, &out).expect("the drive runs");
        let bytes = stills
            .iter()
            .map(|p| std::fs::read(p).expect("a still's file"))
            .collect();
        let _ = std::fs::remove_dir_all(&out);
        Some(bytes)
    }

    /// **A drive of three events, held to its stills' bytes** (item 5389,
    /// §78.3). The page's still is the pinned one; every still is a whole
    /// 1920 × 1080 picture; each event changed the picture; and a second
    /// run of the same file writes the same bytes, still for still, so a
    /// drive's picture is the file's and not the run's.
    #[test]
    fn a_drive_of_three_events_is_held_to_its_stills() {
        let Some(first) = three("three-a", THREE) else {
            return;
        };
        assert_eq!(first.len(), 3, "three stills");
        for (i, b) in first.iter().enumerate() {
            assert_eq!(
                b.len(),
                54 + 1920 * 1080 * 3,
                "still {i} is not a whole picture"
            );
        }
        assert_eq!(
            fnv(&first[0]),
            PAGE_ON_START,
            "the page after `key Up` is not the pinned picture ({:#018x})",
            fnv(&first[0])
        );
        assert_ne!(first[0], first[1], "Enter on Start left the page drawn");
        assert_ne!(first[1], first[2], "the press changed no pixel");
        let second = three("three-b", THREE).expect("the install is there");
        for (i, (a, b)) in first.iter().zip(&second).enumerate() {
            assert!(a == b, "still {i} differs between two runs of one file");
        }
    }

    /// The driver's clock on by `ms`, a present each 16 ms and on the
    /// last: what a `tick` line is, written again here against the
    /// driver's own `tick`.
    fn presents(d: &mut Driver, ms: u64) {
        let start = d.app.now_ms();
        let mut t = start;
        while t < start + ms {
            t = (t + 16).min(start + ms);
            d.tick(t);
        }
    }

    /// Slot 0's first unit named `what` on the screen, and its pixel.
    fn on_screen(d: &Driver, what: &str) -> (sim::observe::ObjId, (i32, i32)) {
        let scene = d.app.world.runner.scene(Some(0));
        let m = d.app.camera.to_screen_matrix();
        let size = d.app.size().unwrap();
        scene
            .units
            .iter()
            .filter(|u| u.owner == 0 && u.health > 0)
            .filter(|u| {
                u.ty.and_then(|t| d.app.world.names.units.get(t))
                    .map(String::as_str)
                    == Some(what)
            })
            .find_map(|u| {
                let a = render::camera::world_to_screen(
                    &m,
                    &pinned_screen(),
                    u.pos.x,
                    u.pos.y,
                    u.z,
                    Some(size),
                );
                (!a.off_screen
                    && (100..size.0 - 100).contains(&a.x)
                    && (100..size.1 - 300).contains(&a.y))
                .then_some((u.id, (a.x, a.y)))
            })
            .unwrap_or_else(|| panic!("no {what} of slot 0 on the screen"))
    }

    /// The recording so far as its file's bytes.
    fn recorded(d: &Driver, tag: &str) -> Vec<u8> {
        let dir = scratch(tag);
        let path = dir.join("game.rcx");
        d.app
            .recording
            .as_ref()
            .expect("the game is recorded")
            .save_to(&path, d.app.world.runner.frame())
            .expect("the recording saves");
        let bytes = std::fs::read(&path).expect("the saved file");
        let _ = std::fs::remove_dir_all(&dir);
        bytes
    }

    /// **A drive mints the tests' driver's orders, byte for byte** (item
    /// 5389, §78.3). One walk, twice: the tests' driver by its own methods
    /// (`key`, `click`, `tick`: the handlers `Hud:`'s rows hold), and the
    /// same events as a drive's text through [`run`]. The Scout is
    /// selected by a press and sent by a right press, the city is
    /// selected and its first live cell pressed; both sides mint the same
    /// orders on the same frames, and the recording each would save is
    /// the same file. `moved` moves the drive's right press and nothing
    /// else: the comparison's own perturbation, held red below.
    fn walk(moved: (i32, i32)) -> Option<(Vec<u8>, Vec<u8>, usize)> {
        let mut b = Driver::page()?;
        let mut text = String::new();
        b.key(named(NamedKey::ArrowUp));
        b.key(named(NamedKey::Enter));
        text.push_str("key Up\nkey Enter\n");
        presents(&mut b, 1000);
        text.push_str("tick 1000\n");
        let (scout, (x, y)) = on_screen(&b, "Scout");
        b.click(MouseButton::Left, x, y);
        text.push_str(&format!("click left {x} {y}\n"));
        assert_eq!(
            b.app.input.selection,
            [scout],
            "the press selects the Scout"
        );
        // Bare ground to the Scout's lower right.
        let (gx, gy) = (x + 180, y + 140);
        b.click(MouseButton::Right, gx, gy);
        text.push_str(&format!("click right {} {}\n", gx + moved.0, gy + moved.1));
        assert_eq!(b.app.minted.len(), 1, "the right press sends the Scout");
        presents(&mut b, 500);
        text.push_str("tick 500\n");
        // The city, and the first cell of its bar a press orders from.
        let size = b.app.size().unwrap();
        let city = b
            .app
            .world
            .runner
            .scene(Some(0))
            .buildings
            .iter()
            .find(|c| c.owner == 0 && c.id.o == 2000)
            .map(|c| (c.pos.x, c.pos.y, c.z))
            .expect("slot 0's capital");
        let m = b.app.camera.to_screen_matrix();
        let at = render::camera::world_to_screen(
            &m,
            &pinned_screen(),
            city.0,
            city.1,
            city.2,
            Some(size),
        );
        b.click(MouseButton::Left, at.x, at.y);
        text.push_str(&format!("click left {} {}\n", at.x, at.y));
        assert_eq!(
            b.app
                .input
                .selection
                .iter()
                .map(|o| o.o)
                .collect::<Vec<_>>(),
            [2000],
            "the press selects the city"
        );
        let cell = frame::laid_cells(&b.app.world, &b.app.input, size)
            .into_iter()
            .find(|c| matches!(c.event(), Some(input::Event::Train(_))))
            .expect("the city's bar has a cell that trains");
        let (cx, cy) = (cell.rect.x + cell.rect.w / 2, cell.rect.y + cell.rect.h / 2);
        b.click(MouseButton::Left, cx, cy);
        text.push_str(&format!("click left {cx} {cy}\n"));
        assert_eq!(b.app.minted.len(), 2, "the cell's press trains");
        presents(&mut b, 500);
        text.push_str("tick 500\n");

        let mut a = Driver::page()?;
        seat(&mut a.app).expect("a device");
        let out = scratch("walk");
        run(&mut a.app, &text, &out).expect("the drive runs");
        let _ = std::fs::remove_dir_all(&out);
        assert_eq!(
            a.app.world.runner.frame(),
            b.app.world.runner.frame(),
            "the two walks end on different frames"
        );
        let orders = b.app.minted.len();
        if moved == (0, 0) {
            assert_eq!(
                format!("{:?}", a.app.minted),
                format!("{:?}", b.app.minted),
                "the drive minted other orders than the tests' driver"
            );
        }
        Some((recorded(&a, "walk-a"), recorded(&b, "walk-b"), orders))
    }

    /// **A window opened on the lobby starts its game at the game's
    /// start** (item 5389, §78.6; the first drive's D10). `client --lobby`
    /// with no `--frame`, Start pressed: the game stands on frame 1, the
    /// frame a recorded game's opening order is stepped into, never the
    /// still's default 3294 with the computer having played them. A
    /// `--frame N` the command line does give is still where Start opens.
    #[test]
    fn a_window_with_no_frame_named_starts_at_the_start() {
        let Some(mut d) = Driver::page_of(&[]) else {
            return;
        };
        seat(&mut d.app).expect("a device");
        let out = scratch("frame");
        run(&mut d.app, "key Up\nkey Enter\n", &out).expect("the drive runs");
        assert!(d.app.page.is_none(), "Up and Enter left the page up");
        assert_eq!(
            d.app.world.runner.frame(),
            1,
            "Start with no --frame opened the game on another frame"
        );
        let mut d = Driver::page_of(&["--frame", "40"]).expect("the install is there");
        seat(&mut d.app).expect("a device");
        run(&mut d.app, "key Up\nkey Enter\n", &out).expect("the drive runs");
        assert_eq!(
            d.app.world.runner.frame(),
            40,
            "--frame 40 is where Start opens"
        );
        let _ = std::fs::remove_dir_all(&out);
    }

    /// The page's lines as `where` prints them: each line's middle and
    /// its text.
    fn page_lines(app: &App) -> Vec<(i32, String)> {
        whereabouts(app)
            .iter()
            .filter_map(|l| {
                let (_, rest) = l.strip_prefix("page line ")?.split_once(" at y ")?;
                let (y, text) = rest.split_once(':')?;
                Some((y.parse().ok()?, text.trim_start().to_string()))
            })
            .collect()
    }

    /// Where the row reading `row` is drawn, if it is.
    fn drawn_at(app: &App, row: &str) -> Option<i32> {
        page_lines(app)
            .into_iter()
            .find(|(_, t)| t.trim_start_matches('>').trim() == row)
            .map(|(y, _)| y)
    }

    /// The harness page seated, at `size`.
    fn page_at(size: (u32, u32), out: &Path) -> Option<Driver> {
        let mut d = Driver::page()?;
        seat(&mut d.app).expect("a device");
        run(&mut d.app, &format!("resize {} {}\n", size.0, size.1), out).expect("the resize");
        Some(d)
    }

    /// **The opening page does what its last two lines say** (item 5389,
    /// §78.6; the first drive's D1), at 1920 x 1080 and at 1280 x 720, by
    /// a drive. Start is drawn on the page as it opens, and a press on it
    /// starts the game the page opened on, no setting stepped on the way.
    /// Enter on the opening row starts it too. The wheel scrolls the list
    /// to its last row and back and changes neither a setting nor the
    /// cursor's row. Down walks the cursor through every row, and every
    /// row it stands on is drawn.
    #[test]
    fn the_opening_page_does_what_its_last_lines_say() {
        let out = scratch("page");
        for size in [(1920, 1080), (1280, 720)] {
            let at = format!("at {} x {}", size.0, size.1);
            // A press on Start, where the opening page draws it.
            let Some(mut d) = page_at(size, &out) else {
                return;
            };
            let opened = d.app.page.as_ref().expect("the page").choices.clone();
            let y = drawn_at(&d.app, "Start")
                .unwrap_or_else(|| panic!("{at}: the opening page draws no Start"));
            run(&mut d.app, &format!("click left 400 {y}\n"), &out).expect("the click");
            assert!(
                d.app.page.is_none(),
                "{at}: a press on Start started nothing"
            );
            assert_eq!(
                d.app.opened.as_ref(),
                Some(&opened),
                "{at}: the game started is not the page's as it opened"
            );
            // Enter, on the row the page opens on.
            let mut d = page_at(size, &out).expect("the install is there");
            run(&mut d.app, "key Enter\n", &out).expect("the key");
            assert!(
                d.app.page.is_none(),
                "{at}: Enter on the opening row started nothing"
            );
            assert_eq!(d.app.opened.as_ref(), Some(&opened));
            // The wheel, to the list's end and back.
            let mut d = page_at(size, &out).expect("the install is there");
            run(&mut d.app, "wheel -100\n", &out).expect("the wheel");
            assert!(
                drawn_at(&d.app, "Remove the last seat").is_some(),
                "{at}: the wheel does not reach the list's last row: {:#?}",
                page_lines(&d.app)
            );
            assert!(
                drawn_at(&d.app, "Start").is_some(),
                "{at}: Start is not drawn on the scrolled page"
            );
            let page = d.app.page.as_ref().expect("the page");
            assert_eq!(
                (page.row, &page.choices),
                (0, &opened),
                "{at}: the wheel moved the cursor or a setting"
            );
            run(&mut d.app, "wheel 100\n", &out).expect("the wheel");
            assert!(
                drawn_at(&d.app, "Teams & Allies: Survival of the Fittest").is_some(),
                "{at}: the wheel does not come back to the first row"
            );
            // Down, through every row.
            let rows = d.app.page.as_ref().expect("the page").rows().len();
            for k in 0..rows {
                run(&mut d.app, "key Down\n", &out).expect("the key");
                let page = d.app.page.as_ref().expect("Down left the page");
                assert_eq!(page.row, (k + 1) % rows);
                let marked = page_lines(&d.app)
                    .iter()
                    .filter(|(_, t)| t.starts_with('>'))
                    .count();
                assert_eq!(
                    marked, 1,
                    "{at}: the cursor's row {} of {rows} is not drawn",
                    page.row
                );
            }
        }
        let _ = std::fs::remove_dir_all(&out);
    }

    /// The pixels of `rgba` within 150 of `(x, y)` that are the pure
    /// `colour`, a ghost's ink: no figure, ground or roof is drawn in it.
    fn inked(rgba: &[u8], size: (u32, u32), (x, y): (i32, i32), colour: [u8; 3]) -> usize {
        let (w, h) = (size.0 as i32, size.1 as i32);
        let mut n = 0;
        for py in (y - 150).max(0)..(y + 150).min(h) {
            for px in (x - 150).max(0)..(x + 150).min(w) {
                let i = ((py * w + px) * 4) as usize;
                n += usize::from(rgba[i..i + 3] == colour);
            }
        }
        n
    }

    /// **The placement tells allowed ground from refused, and a press on
    /// refused ground places nothing** (item 5389, §78.6; the first
    /// drive's D3), by a drive. A Citizen selected and the Farm armed by
    /// its key: over open grass the footprint is drawn in the clear
    /// site's green and never in the refusal's red; over the capital's
    /// own buildings it is drawn in red and never in green. A press over
    /// the capital mints no order and leaves the Farm armed, as
    /// `Options::picked_spot@00721c40` returns where
    /// `GroupData::validate_build@00708620` answers 0; the next press, on
    /// the grass, mints the build.
    #[test]
    fn the_placement_tells_refused_ground_and_a_press_there_places_nothing() {
        let Some(mut d) = Driver::page() else {
            return;
        };
        seat(&mut d.app).expect("a device");
        let out = scratch("ghost");
        let go = |d: &mut Driver, text: String| run(&mut d.app, &text, &out).expect("the drive");
        go(
            &mut d,
            "key Up\nkey Enter\nmove 960 700\ntick 1000\n".into(),
        );
        let (citizen, (x, y)) = on_screen(&d, "Citizen");
        // The Build cell opens the page, where F is the Farm's (entry
        // 195; plain F with the page shut is `OPTION_FORWARD`'s, item 5411).
        go(&mut d, format!("click left {x} {y}\n"));
        let build = cell_at(&d, (0, 1));
        go(
            &mut d,
            format!("click left {} {}\nkey f\n", build.0, build.1),
        );
        assert_eq!(
            d.app.input.selection,
            [citizen],
            "the press selects the Citizen"
        );
        assert!(d.app.input.armed(), "F on a Citizen arms the Farm");
        let size = d.app.size().unwrap();
        let city = d
            .app
            .world
            .runner
            .scene(Some(0))
            .buildings
            .iter()
            .find(|c| c.owner == 0 && c.id.o == 2000)
            .map(|c| (c.pos.x, c.pos.y, c.z))
            .expect("slot 0's capital");
        let m = d.app.camera.to_screen_matrix();
        let on_city = render::camera::world_to_screen(
            &m,
            &pinned_screen(),
            city.0,
            city.1,
            city.2,
            Some(size),
        );
        let (on_city, on_grass) = ((on_city.x, on_city.y), (1100, 620));
        let (green, red) = ([0, 255, 0], [255, 0, 0]);
        // The outline, on each ground.
        go(&mut d, format!("move {} {}\n", on_grass.0, on_grass.1));
        let (rgba, dims) = frame(&mut d.app).expect("a still");
        let (g, r) = (
            inked(&rgba, dims, on_grass, green),
            inked(&rgba, dims, on_grass, red),
        );
        assert!(
            g > 50 && r == 0,
            "over open grass the footprint is {g} green pixels and {r} red"
        );
        go(&mut d, format!("move {} {}\n", on_city.0, on_city.1));
        let (rgba, dims) = frame(&mut d.app).expect("a still");
        let (g, r) = (
            inked(&rgba, dims, on_city, green),
            inked(&rgba, dims, on_city, red),
        );
        assert!(
            r > 50 && g == 0,
            "over the capital the footprint is {r} red pixels and {g} green"
        );
        // The press, on each ground.
        let minted = d.app.minted.len();
        go(&mut d, format!("click left {} {}\n", on_city.0, on_city.1));
        assert_eq!(
            &d.app.minted[minted..],
            &[],
            "a press over the capital minted an order"
        );
        assert!(d.app.input.armed(), "the refused press let the Farm go");
        go(
            &mut d,
            format!("click left {} {}\n", on_grass.0, on_grass.1),
        );
        assert_eq!(
            d.app.minted.len(),
            minted + 1,
            "a press on the grass places"
        );
        assert!(
            matches!(
                d.app.minted[minted].2.last(),
                Some(rondata::commands::Command::Build { build: 417, .. })
            ),
            "{:?}",
            d.app.minted[minted]
        );
        let _ = std::fs::remove_dir_all(&out);
    }

    /// The harness game with the first Citizen on the screen selected,
    /// seated, a second in.
    fn citizen_selected(out: &Path) -> Option<Driver> {
        let mut d = Driver::page()?;
        seat(&mut d.app).expect("a device");
        run(
            &mut d.app,
            "key Up\nkey Enter\nmove 960 700\ntick 1000\n",
            out,
        )
        .expect("the start");
        let (citizen, (x, y)) = on_screen(&d, "Citizen");
        run(&mut d.app, &format!("click left {x} {y}\n"), out).expect("the press");
        assert_eq!(
            d.app.input.selection,
            [citizen],
            "the press selects the Citizen"
        );
        Some(d)
    }

    /// The middle of the bar's cell at grid `(col, row)`, as the art lays
    /// the bar on the driver's window: the cell `option`'s own, read off
    /// a Citizen's standard cells, moved by whole cells.
    fn cell_at(d: &Driver, grid: (i32, i32)) -> (i32, i32) {
        let size = d.app.size().unwrap();
        let who = d.app.input.player;
        let frame = frame::console_frame(&d.app.world, who).expect("the console's art");
        let art = frame.slot_art.as_ref().expect("the slots' art");
        let (bx, by) = frame.bar_origin(size);
        let i = usize::try_from(grid.1 * art.cells.0 + grid.0).expect("a cell of the grid");
        let (x0, y0, x1, y1) = frame.slot_spans[i];
        (bx + (x0 + x1) / 2, by + (y0 + y1) / 2)
    }

    /// **A build page is the bar's cells, and a cell arms as its key does**
    /// (item 5392, `docs/RENDERER.md` §6.28), by a drive. A Citizen
    /// selected, the Build cell pressed: the page's cells are laid on the
    /// bar's grid, the Farm's at its rules' cell (0, 1) and BACK, NEXT and
    /// CANCEL at (2, 3), (3, 3) and (4, 3), as every page on disk has
    /// them; no box of the text roster stands. A press on the Farm's cell
    /// and a press on the ground mints what F and the same press mint: the
    /// two recordings are one file, byte for byte.
    #[test]
    fn a_build_page_is_the_bar_s_cells_and_a_cell_arms_as_its_key_does() {
        let out = scratch("cells");
        let Some(mut by_key) = citizen_selected(&out) else {
            return;
        };
        let build = cell_at(&by_key, (0, 1));
        run(
            &mut by_key.app,
            &format!(
                "click left {} {}\nkey f\nclick left 1100 620\ntick 500\n",
                build.0, build.1
            ),
            &out,
        )
        .expect("the key");
        assert_eq!(by_key.app.minted.len(), 1, "F and a press place the Farm");

        let mut by_cell = citizen_selected(&out).expect("the install is there");
        let build = cell_at(&by_cell, (0, 1));
        run(
            &mut by_cell.app,
            &format!("click left {} {}\n", build.0, build.1),
            &out,
        )
        .expect("the Build cell");
        assert_eq!(
            by_cell.app.input.page,
            Some(0),
            "the Build cell opens its page"
        );
        // The page, as the bar's cells.
        let size = by_cell.app.size().unwrap();
        let who = by_cell.app.input.player;
        let cells = frame::laid_cells(&by_cell.app.world, &by_cell.app.input, size);
        let at = |option: i32, ty: i32| {
            cells
                .iter()
                .find(|c| c.slot.option == option && c.slot.ty == ty)
                .map(|c| c.slot.grid)
        };
        assert_eq!(at(0, 417), Some((0, 1)), "the Farm's cell: {cells:?}");
        assert_eq!(at(input::OPTION_BACK, -1), Some((2, 3)));
        assert_eq!(at(input::OPTION_NEXT, -1), Some((3, 3)));
        assert_eq!(at(input::OPTION_CANCEL, -1), Some((4, 3)));
        let scene = by_cell.app.world.runner.scene(Some(who));
        let sim = Some(by_cell.app.world.runner.sim());
        let boxes = hud::roster_beside(&by_cell.app.input, &scene, sim, size, &cells);
        assert!(
            boxes.is_empty(),
            "{} boxes of the text roster stand beside the page's cells",
            boxes.len()
        );
        // The Farm's cell, then the ground.
        let farm = cell_at(&by_cell, (0, 1));
        run(
            &mut by_cell.app,
            &format!(
                "click left {} {}\nclick left 1100 620\ntick 500\n",
                farm.0, farm.1
            ),
            &out,
        )
        .expect("the Farm's cell");
        assert_eq!(
            format!("{:?}", by_cell.app.minted),
            format!("{:?}", by_key.app.minted),
            "the cell minted other orders than the key"
        );
        assert!(
            recorded(&by_cell, "cells-a") == recorded(&by_key, "cells-b"),
            "the cell's recording is not the key's"
        );
        let _ = std::fs::remove_dir_all(&out);
    }

    /// **A clear site the leader cannot pay for places nothing, and the
    /// build stays armed** (item 5395, `docs/CLIENT_INPUT.md` §78.7), by a
    /// drive. A Citizen selected, the stockpile emptied (a state no drive
    /// of a second reaches, set on the walk as item 5335's tests set
    /// theirs), the Farm armed by F: a press on open grass mints no order
    /// and the Farm stays armed, as `Options::picked_spot@00721c40`
    /// returns where `GroupData::validate_build@00708620` answers 0, which
    /// it does on a clear site where `TypeData::can_pay_cost@00667570`
    /// does not pay. The stockpile given back, the same press mints the
    /// build.
    #[test]
    fn a_site_the_leader_cannot_pay_for_places_nothing() {
        let out = scratch("afford");
        let Some(mut d) = citizen_selected(&out) else {
            return;
        };
        let who = usize::from(d.app.input.player);
        let sim = d.app.world.runner.sim_mut_for_a_test();
        let held = std::mem::take(&mut sim.economy.ledgers[who].bucket);
        let build = cell_at(&d, (0, 1));
        let drive = format!(
            "click left {} {}\nkey f\nclick left 1100 620\n",
            build.0, build.1
        );
        run(&mut d.app, &drive, &out).expect("the drive");
        assert_eq!(
            &d.app.minted[..],
            &[],
            "a press on a site the leader cannot pay for minted an order"
        );
        assert!(d.app.input.armed(), "the refused press let the Farm go");
        d.app.world.runner.sim_mut_for_a_test().economy.ledgers[who].bucket = held;
        // Past the double's time: a double under a pick does nothing (§66.6).
        run(&mut d.app, "tick 500\nclick left 1100 620\n", &out).expect("the drive");
        assert!(
            matches!(
                d.app.minted.first().and_then(|o| o.2.last()),
                Some(rondata::commands::Command::Build { build: 417, .. })
            ),
            "with the stockpile back the press places: {:?}",
            d.app.minted
        );
        let _ = std::fs::remove_dir_all(&out);
    }

    /// **`resign` ends a game by its own resignation** (item 5492,
    /// `docs/CLIENT_INPUT.md` §111.4): on the harness game the end window
    /// is shut before the line and open once a frame has stepped, the
    /// game's recording carries the `resign`, a still with the window is
    /// another picture, `where` names its buttons, and Tab and Space walk
    /// it as a window's keys do; on the page the line is refused.
    #[test]
    fn a_drive_s_resign_opens_the_end_window() {
        let out = scratch("resign");
        let Some(mut d) = Driver::game() else {
            return;
        };
        seat(&mut d.app).expect("a device");
        run(&mut d.app, "tick 100\n", &out).expect("the drive");
        assert!(!d.app.world.runner.sim().game_over() && !d.app.end.open);
        let (before, _) = frame(&mut d.app).expect("a still");
        run(&mut d.app, "resign\ntick 200\n", &out).expect("the drive");
        assert!(d.app.world.runner.sim().game_over(), "the game went on");
        assert!(d.app.end.open, "the end window did not open");
        let bytes = recorded(&d, "resign-file");
        let path = out.join("resign-read.rec");
        std::fs::write(&path, bytes).expect("the file");
        let rec = rondata::recgame::read(path.to_str().unwrap()).expect("it reads back");
        let carried = rec.packages.iter().any(|p| {
            rondata::commands::decode(&p.data).is_ok_and(|c| {
                c.contains(&rondata::commands::Command::Resign {
                    play: i32::from(d.app.input.player),
                })
            })
        });
        assert!(carried, "the recording carries no resign");
        let (after, _) = frame(&mut d.app).expect("a still");
        assert!(before != after, "the still shows no window");
        let named: Vec<String> = whereabouts(&d.app)
            .into_iter()
            .filter(|l| l.starts_with("end button"))
            .collect();
        assert_eq!(named.len(), 4, "{named:?}");
        assert!(named[0].ends_with("Examine Map (the focus)"), "{named:?}");
        run(&mut d.app, "key Tab\nkey Tab\nkey Tab\nkey Space\n", &out).expect("the drive");
        assert!(d.app.page.is_some(), "Space on Quit left no game");
        let refused = run(&mut d.app, "resign\n", &out);
        assert!(
            refused.as_ref().is_err_and(|e| e.contains("line 1")),
            "{refused:?}"
        );
        let _ = std::fs::remove_dir_all(&out);
    }

    #[test]
    fn a_drive_mints_the_tests_driver_s_orders() {
        let Some((drive, driver, orders)) = walk((0, 0)) else {
            return;
        };
        assert_eq!(orders, 2, "the walk mints a move and a train");
        assert!(
            drive == driver,
            "the drive's recording ({} bytes) is not the tests' driver's ({} bytes)",
            drive.len(),
            driver.len()
        );
        // The comparison can fail: the drive's right press forty pixels
        // off sends the Scout elsewhere, and the two files part.
        let (drive, driver, _) = walk((40, 0)).expect("the install is there");
        assert!(
            drive != driver,
            "a right press forty pixels off minted the same file: the comparison cannot fail"
        );
    }
}
