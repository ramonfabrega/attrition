//! **Who holds the mouse, through the window** (items 5482 and 5505,
//! `docs/CLIENT_INPUT.md` §107.3 and §115, F09): the 82 chains
//! `tools/recomp/mouse_capture.py` ran through the original's routing on
//! run1164's packet, run through `App::on_mouse`, `App::on_moved` and
//! `App::deliver`, each event's receiver, the calls it made and the mouse
//! capture after it, then the console's `dragging`, the package's bytes
//! and `moving_cam` after the chain, against the instrument's pins; and
//! where a pin has them, the drag's width and how far its ground anchor
//! moved.
//!
//! As the instrument: the moves between events are not run (each event
//! reads its own pixel), except `D`, the right stroke past its threshold,
//! which ours measures on the moves; `K` is the pointer's number poked to
//! 14; `G` is the bit poked; a `click` (`Console::left_click`) is recorded
//! and its selection put back, as the instrument answers it. The pixels
//! are ours: the main view's on bare ground, the minimap's at its middle,
//! its corner and its frame by the instrument's offsets from the quad's
//! box. Where the original's hit test names the minimap's own frame,
//! `IFaceMiniMap`, ours has no such window and names the console.
use super::*;
use input::Event;

/// One chain: its name, whether one land unit is selected, its events
/// (`event@pixel`) and its pin.
type Chain = (&'static str, bool, &'static str, &'static str);

/// The original's chains and their pins, `tools/recomp/mouse_capture.py`'s
/// `CHAINS`, `MORE` and `PINNED` (run1164, frame 4528, slot 1), written
/// from that file. A pin is each event, its receiver (`c` the console, `m`
/// the minimap), its calls (`cam` the minimap's camera, `click` the
/// console's click, `map<n>` its `map_click`, `=1` a key taken) and the
/// holder after it; then `dragging/bytes/moving_cam`, and `w` the width
/// with the anchor's move.
const CHAINS: [Chain; 82] = [
    (
        "cycle_release_on_map",
        true,
        "R+@main D@main2 L+@main2 L-@main2 R-@map",
        "R+cc L+cc L-c- R-m- 2/27/0",
    ),
    (
        "cycle_release_on_map_then_click",
        true,
        "R+@main D@main2 L+@main2 L-@main2 R-@map L+@main L-@main",
        "R+cc L+cc L-c- R-m- L+cc L-c- 2/27/0",
    ),
    (
        "cycle_release_on_main",
        true,
        "R+@main D@main2 L+@main2 L-@main2 R-@main3",
        "R+cc L+cc L-c- R-c- 0/27/0",
    ),
    (
        "still_click_release_on_map",
        true,
        "K@main R+@main L+@main L-@main R-@map",
        "R+cc L+cc L-cclick- R-m- 0/27/0",
    ),
    (
        "empty_right_held_left_on_map",
        false,
        "R+@main L+@map L-@map R-@map",
        "R+cc L+cc L-cclick- R-m- 0/0/0",
    ),
    (
        "empty_left_held_right_on_map",
        false,
        "L+@main R+@map R-@map L-@map",
        "L+cc R+cc R-c- L-m- 0/0/0",
    ),
    (
        "map_right_release_on_main",
        true,
        "R+@map R-@main",
        "R+mm R-m- 0/0/0",
    ),
    (
        "main_right_release_on_map",
        true,
        "R+@main R-@map",
        "R+cc R-c- 0/27/0",
    ),
    (
        "map_right_left_on_main",
        true,
        "R+@map L+@main L-@main R-@main",
        "R+mm L+mcamm L-m- R-c- 0/0/0",
    ),
    (
        "map_left_right_on_main",
        true,
        "L+@map R+@main R-@main L-@main",
        "L+mcamm R+mm R-m- L-c- 0/0/1",
    ),
    (
        "mid_map_left_main",
        true,
        "M+@map L+@main L-@main M-@map",
        "M+m- L+mcamm L-m- M-m- 0/0/0",
    ),
    (
        "mid_main_left_map",
        true,
        "M+@main L+@map L-@map M-@main",
        "M+c- L+cc L-cclick- M-c- 0/0/0",
    ),
    (
        "mid_map_right_main",
        true,
        "M+@map R+@main R-@main M-@map",
        "M+m- R+mm R-m- M-m- 0/0/0",
    ),
    (
        "mid_main_release_map",
        true,
        "M+@main M-@map",
        "M+c- M-m- 0/0/0",
    ),
    (
        "mid_main",
        true,
        "M+@main M-@main",
        "M+c- M-cmap3- 0/0/0",
    ),
    (
        "mid_map",
        true,
        "M+@map M-@map",
        "M+m- M-mmap3- 0/0/0",
    ),
    (
        "right_held_mid_map_left_main",
        true,
        "R+@main D@main2 M+@map L+@main L-@main M-@map R-@main3",
        "R+cc M+cc L+cc L-c- M-m- R-c- 0/27/0",
    ),
    (
        "right_freed_mid_map_left_main",
        true,
        "R+@main D@main2 L+@main2 L-@main2 M+@map L+@main L-@main M-@map R-@main3",
        "R+cc L+cc L-c- M+m- L+mcamm L-m- M-m- R-c- 0/27/0",
    ),
    (
        "right_freed_mid_main_left_map",
        true,
        "R+@main D@main2 L+@main2 L-@main2 M+@main L+@map L-@map M-@main R-@main3",
        "R+cc L+cc L-c- M+c- L+cc L-c- M-c- R-c- 0/27/0",
    ),
    (
        "map_left_mid_click",
        true,
        "L+@map M+@map M-@map L-@main",
        "L+mcamm M+mm M-mmap3- L-c- 0/0/1",
    ),
    (
        "map_left_mid_click_map",
        true,
        "L+@map M+@map M-@map L-@map",
        "L+mcamm M+mm M-mmap3- L-m- 0/0/0",
    ),
    (
        "main_left_mid_map",
        true,
        "L+@main M+@map M-@map L-@main",
        "L+cc M+cc M-cmap3c L-cclick- 0/0/0",
    ),
    (
        "extra_map_left_main",
        true,
        "X+@map L+@main L-@main X-@map",
        "X+m- L+mcamm L-m- X-mmap4- 0/0/0",
    ),
    (
        "extra_main_left_map",
        true,
        "X+@main L+@map L-@map X-@main",
        "X+c- L+cc L-cclick- X-cmap4- 0/0/0",
    ),
    (
        "extra_main_release_map",
        true,
        "X+@main X-@map",
        "X+c- X-mmap4- 0/0/0",
    ),
    (
        "map_left_extra",
        true,
        "L+@map X+@map X-@map L-@main",
        "L+mcamm X+mm X-mmap4m L-m- 0/0/0",
    ),
    (
        "decided_cycle",
        true,
        "G@main R+@main D@main2 L+@main2 L-@main2 R-@main3",
        "R+cc L+cc L-cclick- R-c- 0/0/0",
    ),
    (
        "decided_drag",
        true,
        "G@main R+@main D@main2 R-@main3",
        "R+cc R-c- 0/0/0",
    ),
    (
        "decided_still",
        true,
        "G@main R+@main R-@main",
        "R+cc R-c- 0/0/0",
    ),
    (
        "decided_under_drag",
        true,
        "R+@main D@main2 G@main2 L+@main2 L-@main2 R-@main3",
        "R+cc L+cc L-cclick- R-c- 0/0/0",
    ),
    (
        "decided_map_right",
        true,
        "G@main R+@map R-@map",
        "R+mm R-m- 0/0/0",
    ),
    (
        "map_right",
        true,
        "R+@map R-@map",
        "R+mm R-m- 0/27/0",
    ),
    (
        "decided_left",
        true,
        "G@main L+@main L-@main",
        "L+cc L-cclick- 0/0/0",
    ),
    (
        "decided_map_left",
        true,
        "G@main L+@map L-@map",
        "L+mcamm L-m- 0/0/0",
    ),
    (
        "diplo_right",
        true,
        "O@main R+@main R-@main",
        "O-- R+IFaceDiplo- R-IFaceDiplo- 0/0/0",
    ),
    (
        "diplo_left",
        true,
        "O@main L+@main L-@main",
        "O-- L+IFaceDiplo- L-IFaceDiplo- 0/0/0",
    ),
    (
        "diplo_mid",
        true,
        "O@main M+@main M-@main",
        "O-- M+IFaceDiplo- M-IFaceDiplo- 0/0/0",
    ),
    (
        "diplo_extra",
        true,
        "O@main X+@main X-@main",
        "O-- X+IFaceDiplo- X-IFaceDiplo- 0/0/0",
    ),
    (
        "diplo_map_left",
        true,
        "O@main L+@map L-@map",
        "O-- L+IFaceDiplo- L-IFaceDiplo- 0/0/0",
    ),
    (
        "diplo_map_right",
        true,
        "O@main R+@map R-@map",
        "O-- R+IFaceDiplo- R-IFaceDiplo- 0/0/0",
    ),
    (
        "diplo_wheel",
        true,
        "O@main W+@main W-@main",
        "O-- W+-- W--- 0/0/0",
    ),
    (
        "diplo_under_drag",
        true,
        "R+@main D@main2 O@main2 R-@main",
        "R+cc O-- R-IFaceDiplo- 2/0/0",
    ),
    (
        "diplo_under_drag_then_click",
        true,
        "R+@main D@main2 O@main2 R-@main C@main L+@main L-@main R+@main R-@main",
        "R+cc O-- R-IFaceDiplo- C-- L+cc L-c- R+cc R-c- 0/27/0",
    ),
    (
        "diplo_under_left",
        true,
        "L+@main O@main L-@main C@main L+@main L-@main",
        "L+cc O-- L-IFaceDiplo- C-- L+cc L-cclick- 0/0/0",
    ),
    (
        "diplo_under_map_left",
        true,
        "L+@map O@map L-@map",
        "L+mcamm O-- L-IFaceDiplo- 0/0/1",
    ),
    (
        "follow_main",
        true,
        "L+@map R+@main R-@main L-@main H@main",
        "L+mcamm R+mm R-m- L-c- Hc- 0/0/1",
    ),
    (
        "follow_frame",
        true,
        "L+@map R+@main R-@main L-@main H@frame",
        "L+mcamm R+mm R-m- L-c- HIFaceMiniMap- 0/0/1",
    ),
    (
        "follow_map",
        true,
        "L+@map R+@main R-@main L-@main H@map",
        "L+mcamm R+mm R-m- L-c- Hm- 0/0/1",
    ),
    (
        "follow_corner",
        true,
        "L+@map R+@main R-@main L-@main H@corner",
        "L+mcamm R+mm R-m- L-c- HIFaceMiniMap- 0/0/0",
    ),
    (
        "follow_main_click",
        true,
        "L+@map R+@main R-@main L-@main L+@main L-@main R+@main R-@main",
        "L+mcamm R+mm R-m- L-c- L+cc L-cclick- R+cc R-c- 0/27/1",
    ),
    (
        "follow_map_release",
        true,
        "L+@map R+@main R-@main L-@main L+@main L-@map",
        "L+mcamm R+mm R-m- L-c- L+cc L-cclick- 0/0/1",
    ),
    (
        "follow_diplo",
        true,
        "L+@map R+@main R-@main L-@main O@main H@corner L+@map L-@map",
        "L+mcamm R+mm R-m- L-c- O-- HIFaceDiplo- L+IFaceDiplo- L-IFaceDiplo- 0/0/1",
    ),
    (
        "mid_wheel",
        true,
        "M+@main W-@main M-@main",
        "M+c- W-map3- M-cmap3- 0/0/0",
    ),
    (
        "wheel",
        true,
        "W+@main W-@main",
        "W+map1- W-map2- 0/0/0",
    ),
    (
        "wheel_drag",
        true,
        "R+@main D@main2 W-@main2 W-@main2 W+@main2 R-@main3",
        "R+cc W--c W--c W+-c R-c- 0/27/0 w55 0,0",
    ),
    (
        "wheel_drag_top",
        true,
        "R+@main D@main2 W-@main2 W-@main2 W-@main2 W-@main2 W-@main2 W-@main2 W-@main2 W-@main2 W-@main2 W-@main2 W-@main2 W-@main2 R-@main3",
        "R+cc W--c W--c W--c W--c W--c W--c W--c W--c W--c W--c W--c W--c R-c- 0/27/0 w100 0,0",
    ),
    (
        "wheel_drag_foot",
        true,
        "R+@main D@main2 W+@main2 W+@main2 W+@main2 W+@main2 W+@main2 W+@main2 W+@main2 W+@main2 W+@main2 W+@main2 W+@main2 W+@main2 R-@main3",
        "R+cc W+-c W+-c W+-c W+-c W+-c W+-c W+-c W+-c W+-c W+-c W+-c W+-c R-c- 0/27/0 w0 0,0",
    ),
    (
        "wheel_still",
        true,
        "R+@main W-@main R-@main",
        "R+cc W--c R-c- 0/27/0",
    ),
    (
        "wheel_still_target",
        true,
        "K@main R+@main W-@main R-@main",
        "R+cc W-map2c R-c- 0/27/0",
    ),
    (
        "wheel_empty",
        false,
        "R+@main D@main2 W-@main2 R-@main3",
        "R+cc W-map2c R-c- 0/0/0 w-1 0,0",
    ),
    (
        "wheel_left",
        true,
        "L+@main W-@main L-@main",
        "L+cc W-map2c L-cclick- 0/0/0",
    ),
    (
        "wheel_both",
        true,
        "K@main R+@main L+@main W-@main R-@main",
        "R+cc L+cc W-map2c R-c- 0/0/0",
    ),
    (
        "wheel_drag_over_map",
        true,
        "R+@main D@main2 W-@map R-@main3",
        "R+cc W--c R-c- 0/27/0 w55 0,0",
    ),
    (
        "wheel_over_map",
        true,
        "W-@map",
        "W--- 0/0/0",
    ),
    (
        "wheel_decided",
        true,
        "R+@main D@main2 G@main2 W-@main2 R-@main3",
        "R+cc W-map2c R-c- 0/0/0 w50 0,0",
    ),
    (
        "key_21",
        true,
        "R+@main D@main2 V21@main2 R-@main3",
        "R+cc V21c=1c R-c- 0/27/0 w50 0,-96",
    ),
    (
        "key_22",
        true,
        "R+@main D@main2 V22@main2 R-@main3",
        "R+cc V22c=1c R-c- 0/27/0 w50 96,0",
    ),
    (
        "key_23",
        true,
        "R+@main D@main2 V23@main2 R-@main3",
        "R+cc V23c=1c R-c- 0/27/0 w50 0,96",
    ),
    (
        "key_24",
        true,
        "R+@main D@main2 V24@main2 R-@main3",
        "R+cc V24c=1c R-c- 0/27/0 w50 -96,0",
    ),
    (
        "key_25",
        true,
        "R+@main D@main2 V25@main2 R-@main3",
        "R+cc V25c=1c R-c- 0/27/0 w50 -69,69",
    ),
    (
        "key_26",
        true,
        "R+@main D@main2 V26@main2 R-@main3",
        "R+cc V26c=1c R-c- 0/27/0 w50 -69,-68",
    ),
    (
        "key_27",
        true,
        "R+@main D@main2 V27@main2 R-@main3",
        "R+cc V27c=1c R-c- 0/27/0 w50 96,0",
    ),
    (
        "key_28",
        true,
        "R+@main D@main2 V28@main2 R-@main3",
        "R+cc V28c=1c R-c- 0/27/0 w50 68,69",
    ),
    (
        "key_61",
        true,
        "R+@main D@main2 V61@main2 R-@main3",
        "R+cc V61c=1c R-c- 0/27/0 w50 0,96",
    ),
    (
        "key_62",
        true,
        "R+@main D@main2 V62@main2 R-@main3",
        "R+cc V62c=1c R-c- 0/27/0 w50 68,69",
    ),
    (
        "key_63",
        true,
        "R+@main D@main2 V63@main2 R-@main3",
        "R+cc V63c=1c R-c- 0/27/0 w50 96,0",
    ),
    (
        "key_64",
        true,
        "R+@main D@main2 V64@main2 R-@main3",
        "R+cc V64c=1c R-c- 0/27/0 w50 -69,69",
    ),
    (
        "key_65",
        true,
        "R+@main D@main2 V65@main2 R-@main3",
        "R+cc V65c=1c R-c- 0/27/0 w50 -69,-68",
    ),
    (
        "key_66",
        true,
        "R+@main D@main2 V66@main2 R-@main3",
        "R+cc V66c=1c R-c- 0/27/0 w50 96,0",
    ),
    (
        "key_67",
        true,
        "R+@main D@main2 V67@main2 R-@main3",
        "R+cc V67c=1c R-c- 0/27/0 w50 -96,0",
    ),
    (
        "key_68",
        true,
        "R+@main D@main2 V68@main2 R-@main3",
        "R+cc V68c=1c R-c- 0/27/0 w50 -69,-68",
    ),
    (
        "key_69",
        true,
        "R+@main D@main2 V69@main2 R-@main3",
        "R+cc V69c=1c R-c- 0/27/0 w50 0,-96",
    ),
];

/// The instrument's pixels, by name, as ours lays them.
type Pixels = [(&'static str, (i32, i32)); 6];

fn code(w: Option<MouseWindow>) -> &'static str {
    match w {
        None => "-",
        Some(MouseWindow::Console) => "c",
        Some(MouseWindow::Minimap) => "m",
        Some(MouseWindow::Diplomacy) => "IFaceDiplo",
    }
}

/// The harness game with a minimap laid, as `map_right`'s; one of slot 0's
/// units, and the pixels.
fn game() -> Option<(Driver, sim::observe::ObjId, Pixels)> {
    let mut d = Driver::game()?;
    // The chains share one frame, and a recording's turn holds one 512-byte
    // package; the instrument empties the package before each.
    d.app.recording = None;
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
    let quad = minimap::quad(size);
    let left = quad.iter().map(|p| p.0).min().expect("four corners");
    let top = quad.iter().map(|p| p.1).min().expect("four corners");
    let at = [
        ("main", main),
        ("main2", (main.0 + 60, main.1 + 40)),
        ("main3", (main.0 + 100, main.1 + 50)),
        ("map", (mx.floor() as i32, my.floor() as i32)),
        ("corner", (left + 4, top + 4)),
        ("frame", (left - 8, top - 24)),
    ];
    for (name, p) in at {
        assert_eq!(
            d.app.minimap_point(p.0, p.1).is_some(),
            name == "map",
            "{name} {p:?} on the wrong window"
        );
    }
    let unit = own_unit(&d);
    Some((d, unit, at))
}

/// The bit the instrument pokes at `G`, `semaphore[0] & 0x40`.
fn decide(d: &mut Driver, on: bool) {
    let sim = d.app.world.runner.sim_mut_for_a_test();
    sim.leaders.victory_checked = on;
}

/// The key of virtual key `vk` as the window delivers it.
fn delivered(vk: i32, down: bool) -> Delivered {
    let (key, pad) = match vk {
        0x61..=0x69 => {
            let digit = (vk - 0x60) as u8;
            (ch(&digit.to_string()), Some(digit))
        }
        _ => (
            named(match vk {
                0x21 => NamedKey::PageUp,
                0x22 => NamedKey::PageDown,
                0x23 => NamedKey::End,
                0x24 => NamedKey::Home,
                0x25 => NamedKey::ArrowLeft,
                0x26 => NamedKey::ArrowUp,
                0x27 => NamedKey::ArrowRight,
                0x28 => NamedKey::ArrowDown,
                other => panic!("no key {other:#x}"),
            }),
            None,
        ),
    };
    Delivered::Key {
        bare: pad.map(|d| char::from(b'0' + d)),
        key,
        pad,
        down,
    }
}

/// One chain through the window, as the pin spells it.
fn run(
    d: &mut Driver,
    unit: sim::observe::ObjId,
    at: &Pixels,
    (counted, events, pin): (bool, &str, &str),
) -> String {
    let (camera, before) = (d.app.camera, d.app.input.selection.clone());
    decide(d, false);
    let a = &mut d.app;
    a.diplomacy.close();
    a.mouse_capture = None;
    a.internal_capture = None;
    a.map_down = None;
    a.minimap_held = false;
    a.dragging = 0;
    a.left_down = None;
    a.right_down = None;
    a.feel.middle_drag = None;
    a.input.form_presses = 0;
    a.input.drag_form = None;
    a.input.building = false;
    a.pointer_poke = None;
    // A fresh packet's last group, as the instrument pokes `+0x49`: the
    // order's group goes out in full.
    a.input.sent = input::Sent::default();
    let selection = if counted { vec![unit] } else { Vec::new() };
    a.input.selection = selection.clone();
    let minted = a.minted.len();
    let mut trail = Vec::new();
    let mut anchor = None;
    for event in events.split(' ') {
        let (ev, w) = event.split_once('@').expect("an event at a pixel");
        let p = at.iter().find(|a| a.0 == w).expect("a named pixel").1;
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
                anchor = d.app.input.drag_at;
                continue;
            }
            "G" => {
                decide(d, true);
                continue;
            }
            _ => {}
        }
        d.app.cursor = p;
        let look = (d.app.camera.loc_x, d.app.camera.loc_y);
        let zoom = d.app.camera.parallel_distance;
        let (fed, maps) = (d.app.fed.len(), d.app.map_clicks.len());
        let mut calls = String::new();
        let receiver = match ev.split_at(1) {
            ("O" | "C", _) => {
                assert_eq!(d.app.diplomacy.open, ev == "C");
                d.key(named(NamedKey::F9));
                assert_eq!(d.app.diplomacy.open, ev == "O");
                None
            }
            ("H", _) => {
                let w = d.app.mouse_window(false, p);
                d.app.on_moved(p);
                Some(w)
            }
            ("W", way) => {
                let y = if way == "+" { 1.0 } else { -1.0 };
                d.app
                    .deliver(Delivered::Wheel(MouseScrollDelta::LineDelta(0.0, y)));
                // `map_click`'s 1 and 2 are read off the zoom they make.
                let now = d.app.camera.parallel_distance;
                if now != zoom {
                    calls += if now < zoom { "map1" } else { "map2" };
                }
                None
            }
            ("V", vk) => {
                let vk = i32::from_str_radix(vk, 16).expect("a virtual key");
                let was = d.app.input.drag_at;
                d.app.deliver(delivered(vk, true));
                d.app.deliver(delivered(vk, false));
                calls += &format!("c={}", i32::from(d.app.input.drag_at != was));
                None
            }
            (b, way) => {
                let button = match b {
                    "L" => MouseButton::Left,
                    "R" => MouseButton::Right,
                    "M" => MouseButton::Middle,
                    "X" => MouseButton::Back,
                    other => panic!("no event {other}"),
                };
                let w = d.app.mouse_window(way == "+", p);
                d.app.on_mouse(button, way == "+");
                if (d.app.camera.loc_x, d.app.camera.loc_y) != look {
                    calls += "cam";
                }
                Some(w)
            }
        };
        if d.app.fed[fed..].iter().any(|e| {
            matches!(
                e,
                Event::Press { .. } | Event::Click { .. } | Event::Drag { .. }
            )
        }) {
            calls += "click";
            d.app.input.selection = selection.clone();
        }
        for n in d.app.map_clicks[maps..].iter().filter(|n| **n > 2) {
            calls += &format!("map{n}");
        }
        let mut got = receiver.map_or(String::new(), |w| code(Some(w)).to_string()) + &calls;
        if got.is_empty() {
            got += "-";
        }
        trail.push(format!("{ev}{got}{}", code(d.app.mouse_capture)));
    }
    let bytes: usize = d.app.minted[minted..]
        .iter()
        .map(|o| rondata::commands::encode(&o.2).len())
        .sum();
    let mut got = format!(
        "{} {}/{bytes}/{}",
        trail.join(" "),
        d.app.dragging,
        i32::from(d.app.minimap_held)
    );
    if pin.contains(" w") {
        let width = d.app.input.drag_form.map_or(-1, |f| f.1);
        let (dx, dy) = match (anchor, d.app.input.drag_at) {
            (Some(a), Some(b)) => (b.x - a.x, b.y - a.y),
            _ => (0, 0),
        };
        got += &format!(" w{width} {dx},{dy}");
    }
    decide(d, false);
    d.app.diplomacy.close();
    d.app.camera = camera;
    d.app.input.selection = before;
    got
}

/// **The 82 chains route as the original's** (§107.2's table and
/// §115.2 to §115.5's): a second button's press goes to the first's window
/// wherever the pointer is (`internal_capture`), a release to the holder
/// of `mouse_capture`, and a release no window holds to the window under
/// it; the camera's follow, the middle and extra buttons, a decided game,
/// the diplomacy screen, the wheel and the seventeen keys. **Seen red**
/// before item 5482 on six of the first ten, and before item 5505 on
/// RED_COUNT of the 82.
#[test]
fn the_chains_route_as_the_original_s() {
    let Some((mut d, unit, at)) = game() else {
        return;
    };
    let mut parted = Vec::new();
    for (name, counted, events, pin) in CHAINS {
        let got = run(&mut d, unit, &at, (counted, events, pin));
        println!("{name}: {got}");
        // Ours has no `IFaceMiniMap`: its frame is the console's.
        if got != pin.replace("IFaceMiniMap", "c") {
            parted.push(format!("{name}: {got:?} against the pin {pin:?}"));
        }
    }
    assert!(
        parted.is_empty(),
        "{} of {} chains part:\n{}",
        parted.len(),
        CHAINS.len(),
        parted.join("\n")
    );
}

/// **The table is the instrument's**: every pin above stands in
/// `mouse_capture.py` under its chain's name, and that file pins no other.
#[test]
fn the_pins_are_the_instrument_s() {
    let source = include_str!("../../../../tools/recomp/mouse_capture.py");
    let (_, pins) = source.split_once("PINNED = {\n").expect("the pins");
    let (pins, _) = pins.split_once("\n}\n").expect("their end");
    let theirs: Vec<&str> = pins.lines().map(str::trim).collect();
    let ours: Vec<String> = CHAINS
        .iter()
        .map(|(name, _, _, pin)| format!("\"{name}\": \"{pin}\","))
        .collect();
    let (mut a, mut b) = (theirs, ours.iter().map(String::as_str).collect::<Vec<_>>());
    a.sort_unstable();
    b.sort_unstable();
    assert_eq!(a, b);
}
