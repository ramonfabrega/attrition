//! **Who holds the mouse, through the window** (item 5482,
//! `docs/CLIENT_INPUT.md` §107.3, F09): the ten chains
//! `tools/recomp/mouse_capture.py` ran through the original's routing on
//! run1164's packet, run through `App::on_mouse`, each event's receiver,
//! the calls it made and the mouse capture after it, then the console's
//! `dragging` and the package's bytes after the chain, against the
//! instrument's pins.
//!
//! As the instrument: the moves between events are not run (each event
//! reads its own pixel), except `D`, the right stroke past its threshold,
//! which ours measures on the moves; `K` is the pointer's number poked to
//! 14; a `click` (`Console::left_click`) is recorded and its selection put
//! back, as the instrument answers it. The pixels are ours: the main view's
//! on bare ground, the minimap's at its middle.
use super::*;
use input::Event;

/// The original's chains and their pins, `tools/recomp/mouse_capture.py`'s
/// `CHAINS` and `PINNED` (run1164, frame 4528, slot 1): a name, whether one
/// land unit is selected, the events, and the pin, each event's button,
/// `+` press or `-` release, its receiver (`c` the console, `m` the
/// minimap), its calls (`cam` the minimap's camera, `click` the console's
/// click) and the holder after it; then `dragging/bytes`.
/// One chain: its name, whether a unit is selected, its events, its pin.
type Chain = (
    &'static str,
    bool,
    &'static [(&'static str, At)],
    &'static str,
);

const CHAINS: [Chain; 10] = [
    (
        "cycle_release_on_map",
        true,
        &[
            ("R+", At::Main),
            ("D", At::Main2),
            ("L+", At::Main2),
            ("L-", At::Main2),
            ("R-", At::Map),
        ],
        "R+cc L+cc L-c- R-m- 2/27",
    ),
    (
        "cycle_release_on_map_then_click",
        true,
        &[
            ("R+", At::Main),
            ("D", At::Main2),
            ("L+", At::Main2),
            ("L-", At::Main2),
            ("R-", At::Map),
            ("L+", At::Main),
            ("L-", At::Main),
        ],
        "R+cc L+cc L-c- R-m- L+cc L-c- 2/27",
    ),
    (
        "cycle_release_on_main",
        true,
        &[
            ("R+", At::Main),
            ("D", At::Main2),
            ("L+", At::Main2),
            ("L-", At::Main2),
            ("R-", At::Main3),
        ],
        "R+cc L+cc L-c- R-c- 0/27",
    ),
    (
        "still_click_release_on_map",
        true,
        &[
            ("K", At::Main),
            ("R+", At::Main),
            ("L+", At::Main),
            ("L-", At::Main),
            ("R-", At::Map),
        ],
        "R+cc L+cc L-cclick- R-m- 0/27",
    ),
    (
        "empty_right_held_left_on_map",
        false,
        &[
            ("R+", At::Main),
            ("L+", At::Map),
            ("L-", At::Map),
            ("R-", At::Map),
        ],
        "R+cc L+cc L-cclick- R-m- 0/0",
    ),
    (
        "empty_left_held_right_on_map",
        false,
        &[
            ("L+", At::Main),
            ("R+", At::Map),
            ("R-", At::Map),
            ("L-", At::Map),
        ],
        "L+cc R+cc R-c- L-m- 0/0",
    ),
    (
        "map_right_release_on_main",
        true,
        &[("R+", At::Map), ("R-", At::Main)],
        "R+mm R-m- 0/0",
    ),
    (
        "main_right_release_on_map",
        true,
        &[("R+", At::Main), ("R-", At::Map)],
        "R+cc R-c- 0/27",
    ),
    (
        "map_right_left_on_main",
        true,
        &[
            ("R+", At::Map),
            ("L+", At::Main),
            ("L-", At::Main),
            ("R-", At::Main),
        ],
        "R+mm L+mcamm L-m- R-c- 0/0",
    ),
    (
        "map_left_right_on_main",
        true,
        &[
            ("L+", At::Map),
            ("R+", At::Main),
            ("R-", At::Main),
            ("L-", At::Main),
        ],
        "L+mcamm R+mm R-m- L-c- 0/0",
    ),
];

/// The instrument's pixels, as ours lays them: `MAIN`, `MAIN2` and `MAIN3`
/// on the main view (the second and third the first moved by the
/// instrument's offsets), `MAP` on the minimap.
#[derive(Clone, Copy, Debug)]
enum At {
    Main,
    Main2,
    Main3,
    Map,
}

fn code(w: Option<MouseWindow>) -> &'static str {
    match w {
        None => "-",
        Some(MouseWindow::Console) => "c",
        Some(MouseWindow::Minimap) => "m",
    }
}

/// The harness game with a minimap laid, as `map_right`'s; the selection
/// one of slot 0's units, the main view's pixel bare ground, the
/// minimap's its middle.
/// The instrument's four pixels, as ours lays them, in [`At`]'s order.
type Pixels = [(i32, i32); 4];

fn game() -> Option<(Driver, sim::observe::ObjId, Pixels)> {
    let mut d = Driver::game()?;
    let t = d.app.world.runner.terrain();
    let extent = (
        t.width * input::TILES_PER_CELL * input::TILE,
        t.height * input::TILES_PER_CELL * input::TILE,
    );
    d.app.world.minimap = Some(minimap::Background {
        rgba: Vec::new(),
        extent,
    });
    let main = bare_ground(&mut d);
    let size = d.app.size().expect("the driver has a size");
    let (mx, my) = minimap::to_screen(size, extent, extent.0 / 2, extent.1 / 2);
    let map = (mx.floor() as i32, my.floor() as i32);
    let at = [
        main,
        (main.0 + 60, main.1 + 40),
        (main.0 + 100, main.1 + 50),
        map,
    ];
    for (i, p) in at.iter().enumerate() {
        assert_eq!(
            d.app.minimap_point(p.0, p.1).is_some(),
            i == 3,
            "pixel {i} {p:?} on the wrong window"
        );
    }
    let unit = own_unit(&d);
    Some((d, unit, at))
}

/// One chain through the window, as the pin spells it.
fn run(
    d: &mut Driver,
    unit: sim::observe::ObjId,
    at: &Pixels,
    counted: bool,
    events: &[(&str, At)],
) -> String {
    let camera = d.app.camera;
    let a = &mut d.app;
    a.mouse_capture = None;
    a.internal_capture = None;
    a.map_down = None;
    a.minimap_held = false;
    a.dragging = 0;
    a.left_down = None;
    a.right_down = None;
    a.input.form_presses = 0;
    a.input.building = false;
    a.pointer_poke = None;
    // A fresh packet's last group, as the instrument pokes `+0x49`: the
    // order's group goes out in full.
    a.input.sent = input::Sent::default();
    let selection = if counted { vec![unit] } else { Vec::new() };
    a.input.selection = selection.clone();
    let minted = a.minted.len();
    let mut trail = Vec::new();
    for &(ev, w) in events {
        let p = at[w as usize];
        match ev {
            "K" => {
                d.app.pointer_poke = Some(cursor::ATTACK);
                continue;
            }
            "D" => {
                let from = d.app.cursor;
                for k in 1..=4 {
                    d.move_to(
                        from.0 + (p.0 - from.0) * k / 4,
                        from.1 + (p.1 - from.1) * k / 4,
                    );
                }
                continue;
            }
            _ => {}
        }
        let (button, down) = match ev {
            "L+" => (MouseButton::Left, true),
            "L-" => (MouseButton::Left, false),
            "R+" => (MouseButton::Right, true),
            "R-" => (MouseButton::Right, false),
            other => panic!("no event {other}"),
        };
        d.app.cursor = p;
        let receiver = d.app.mouse_window(down, p);
        let (look, fed) = ((d.app.camera.loc_x, d.app.camera.loc_y), d.app.fed.len());
        d.app.on_mouse(button, down);
        let mut calls = String::new();
        if (d.app.camera.loc_x, d.app.camera.loc_y) != look {
            calls += "cam";
        }
        if d.app.fed[fed..].iter().any(|e| {
            matches!(
                e,
                Event::Press { .. } | Event::Click { .. } | Event::Drag { .. }
            )
        }) {
            calls += "click";
            d.app.input.selection = selection.clone();
        }
        trail.push(format!(
            "{ev}{}{calls}{}",
            code(Some(receiver)),
            code(d.app.mouse_capture)
        ));
    }
    let bytes: usize = d.app.minted[minted..]
        .iter()
        .map(|o| rondata::commands::encode(&o.2).len())
        .sum();
    d.app.camera = camera;
    format!("{} {}/{bytes}", trail.join(" "), d.app.dragging)
}

/// **The ten chains route as the original's** (§107.2's table): a second
/// button's press goes to the first's window wherever the pointer is
/// (`internal_capture`), a release to the holder of `mouse_capture`, and
/// a release no window holds to the window under it. Before item 5482 six
/// of the ten parted, as §107.2 read them.
#[test]
fn the_ten_chains_route_as_the_original_s() {
    let Some((mut d, unit, at)) = game() else {
        return;
    };
    let mut parted = Vec::new();
    for (name, counted, events, pin) in CHAINS {
        let got = run(&mut d, unit, &at, counted, events);
        println!("{name}: {got}");
        if got != pin {
            parted.push(format!("{name}: {got:?} against the pin {pin:?}"));
        }
    }
    assert!(
        parted.is_empty(),
        "{} of 10 chains part:\n{}",
        parted.len(),
        parted.join("\n")
    );
}
