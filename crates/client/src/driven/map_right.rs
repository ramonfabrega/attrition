//! **The minimap's two points through the window** (item 5413,
//! `docs/CLIENT_INPUT.md` §77.10, F10): a right press on one minimap city
//! and its release on another reach the input layer as one
//! [`input::Event::MapRightPress`] carrying both points, the minimap's
//! `down_x/down_y` and `down_x2/down_y2`, which the trader arm searches.
use super::*;
use input::Event;

/// The harness game with a minimap laid. The driver draws nothing, so the
/// window's background (`lay_minimap`, a GPU draw) is never made; the
/// window's minimap tests read its extent alone, which is the terrain's.
fn game() -> Option<Driver> {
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
    Some(d)
}

/// The pixel the minimap draws world point `p` at, at the driver's size.
fn pixel(d: &Driver, p: (i32, i32)) -> (i32, i32) {
    let size = d.app.size().expect("the driver has a size");
    let extent = d.app.map_extent().expect("the game has a minimap");
    let (x, y) = minimap::to_screen(size, extent, p.0, p.1);
    (x.floor() as i32, y.floor() as i32)
}

/// **A right stroke from one minimap city to another is one
/// `MapRightPress`**, the press's point and the release's, and the trader
/// arm's search finds a city at each. Before item 5413 the stroke went out
/// as the main view's `RightDrag`, past the slop, and the arm never saw it.
#[test]
fn a_right_stroke_between_two_minimap_cities_carries_both_points() {
    let Some(mut d) = game() else {
        return;
    };
    let player = d.app.input.player;
    let scene = d.app.world.runner.scene(Some(player));
    let cities: Vec<(sim::observe::ObjId, (i32, i32))> = scene
        .buildings
        .iter()
        .filter(|b| b.active && b.village)
        .map(|b| (b.id, (b.pos.x, b.pos.y)))
        .collect();
    assert!(
        cities.len() >= 2,
        "the harness game shows fewer than two cities: {cities:?}"
    );
    let (from, to) = (cities[0], cities[1]);
    let (a, b) = (pixel(&d, from.1), pixel(&d, to.1));
    assert!(
        (a.0 - b.0).abs() + (a.1 - b.1).abs() > 8,
        "the two cities draw within the slop: {a:?} {b:?}"
    );
    let (pa, pb) = (
        d.app
            .minimap_point(a.0, a.1)
            .expect("the first city is on the minimap"),
        d.app
            .minimap_point(b.0, b.1)
            .expect("the second city is on the minimap"),
    );
    // The press, the stroke past the slop in steps, the release.
    d.move_to(a.0, a.1);
    d.press(MouseButton::Right);
    for k in 1..=8 {
        d.move_to(a.0 + (b.0 - a.0) * k / 8, a.1 + (b.1 - a.1) * k / 8);
    }
    let fed = d.app.fed.len();
    d.release(MouseButton::Right);
    assert_eq!(
        &d.app.fed[fed..],
        &[Event::MapRightPress {
            x0: pa.0,
            y0: pa.1,
            x: pb.0,
            y: pb.1,
        }],
        "the stroke from {from:?} to {to:?} on the minimap"
    );
    // The arm's search finds each city at its point.
    let terrain = d.app.world.runner.terrain();
    let cells = frame::laid_cells(&d.app.world, &d.app.input, (1920, 1080));
    let view = input::View {
        matrix: d.app.camera.to_screen_matrix(),
        screen: pinned_screen(),
        size: d.app.size(),
        scene: &scene,
        terrain: &terrain,
        sim: Some(d.app.world.runner.sim()),
        cells: &cells,
        bar: frame::bar_laid(&d.app.world, player),
    };
    let near = |p: (i32, i32)| view.city_near(sim::Pos { x: p.0, y: p.1 });
    assert_eq!((near(pa), near(pb)), (Some(from.0), Some(to.0)));
}

/// The press's window owns the release (`WorldMap::on_right_down@008c7000`
/// and `Console::down` each take the mouse capture). A right click on the
/// minimap, no stroke, is one `MapRightPress` with both ends at its point;
/// a stroke from the minimap to the main view is the minimap's, and its
/// release's point is off the map, so nothing is issued; a stroke from the
/// main view onto the minimap is the main view's drag.
#[test]
fn the_press_s_window_owns_the_right_release() {
    let Some(mut d) = game() else {
        return;
    };
    let extent = d.app.map_extent().expect("the game has a minimap");
    let a = pixel(&d, (extent.0 / 2, extent.1 / 2));
    let pa = d
        .app
        .minimap_point(a.0, a.1)
        .expect("the map's middle is on the minimap");
    d.click(MouseButton::Right, a.0, a.1);
    assert_eq!(
        d.app.fed.last(),
        Some(&Event::MapRightPress {
            x0: pa.0,
            y0: pa.1,
            x: pa.0,
            y: pa.1,
        })
    );
    // Off the minimap: the screen's middle.
    let off = (960, 400);
    assert_eq!(d.app.minimap_point(off.0, off.1), None);
    let stroke = |d: &mut Driver, from: (i32, i32), to: (i32, i32)| {
        d.move_to(from.0, from.1);
        d.press(MouseButton::Right);
        for k in 1..=8 {
            d.move_to(
                from.0 + (to.0 - from.0) * k / 8,
                from.1 + (to.1 - from.1) * k / 8,
            );
        }
        let fed = d.app.fed.len();
        d.release(MouseButton::Right);
        d.app.fed[fed..].to_vec()
    };
    assert_eq!(
        stroke(&mut d, a, off),
        vec![],
        "the minimap's stroke off it"
    );
    // Over an empty selection the main view's press starts no drag, and
    // its release issues nothing (item 5448, `docs/CLIENT_INPUT.md` §87.3).
    d.app.input.selection.clear();
    assert_eq!(stroke(&mut d, off, a), vec![], "over an empty selection");
    d.app.input.selection = vec![own_unit(&d)];
    assert_eq!(
        stroke(&mut d, off, a),
        vec![Event::RightDrag {
            x0: off.0,
            y0: off.1,
            x1: a.0,
            y1: a.1,
        }],
        "the main view's stroke onto the minimap"
    );
}

/// **The original's own points** (item 5557, `docs/CLIENT_INPUT.md`
/// §127): the pixel, and the world point
/// `RenderWindow::mouse_to_xy_plane@007f16a0` answered for it on run1164's
/// packet, a map of 46,080 square, item 5550's run. (433, 1021) is also
/// what run1061's dump prints: `process_move_to 24677 39605`.
const POINTS: [((i32, i32), (i32, i32)); 19] = [
    ((475, 979), (18629, 21382)),
    ((487, 980), (20657, 19932)),
    ((474, 987), (20795, 23839)),
    ((486, 988), (22823, 22389)),
    ((485, 996), (24990, 24845)),
    ((484, 1004), (27157, 27302)),
    ((483, 1012), (29323, 29758)),
    ((482, 1020), (31490, 32215)),
    ((433, 1021), (24677, 39605)),
    ((481, 1028), (33657, 34671)),
    ((493, 1029), (35685, 33221)),
    ((480, 1036), (35823, 37128)),
    ((492, 1037), (37852, 35678)),
    ((479, 1044), (37990, 39584)),
    ((491, 1045), (40018, 38134)),
    ((478, 1052), (40157, 42041)),
    ((490, 1053), (42185, 40591)),
    ((477, 1060), (42323, 44497)),
    ((489, 1061), (44351, 43047)),
];

/// [`game`] with the minimap of a 46,080 square map, the packets' own.
fn game_46080() -> Option<Driver> {
    let mut d = game()?;
    let back = d.app.world.minimap.as_mut().expect("a minimap is laid");
    back.extent = (46080, 46080);
    assert_eq!(d.app.size(), Some(minimap::QUAD_FRAME));
    Some(d)
}

/// **run1061's right click at (433, 1021) orders the move its dump
/// prints**, through the window's own press and release.
#[test]
fn run1061_s_minimap_click_is_its_printed_order() {
    let Some(mut d) = game_46080() else {
        return;
    };
    d.click(MouseButton::Right, 433, 1021);
    let (x, y) = (24677, 39605);
    assert_eq!(
        d.app.fed.last(),
        Some(&Event::MapRightPress { x0: x, y0: y, x, y })
    );
}

/// **The order's point and the camera's follow against the original's**:
/// the worst difference on an axis over [`POINTS`].
#[test]
fn a_minimap_pixel_names_the_original_s_point() {
    let Some(mut d) = game_46080() else {
        return;
    };
    let apart = |a: (i32, i32), b: (i32, i32)| (a.0 - b.0).abs().max((a.1 - b.1).abs());
    let (mut order, mut look) = (0, 0);
    for (at, theirs) in POINTS {
        let ours = d.app.minimap_point(at.0, at.1).expect("on the map");
        d.app.minimap_look(at);
        let eye = (d.app.camera.loc_x as i32, d.app.camera.loc_y as i32);
        println!("{at:?} theirs {theirs:?} order {ours:?} look {eye:?}");
        order = order.max(apart(ours, theirs));
        look = look.max(apart(eye, theirs));
    }
    assert_eq!((order, look), (0, 0), "world units, the worst on an axis");
}

/// **The edge** (item 5557, §127.3): the hit test's quad and the camera's
/// map are not one shape, so a pixel of the minimap can name a point off
/// the map. `WorldMap::on_right_up@008c7050` :65-67 orders nothing there,
/// `update_world_map@008d2ba0` holds the follow to the map, and the
/// trader's press point is held by nothing. A stroke let go of off the
/// quad and on the map orders there, for the holder takes the release
/// wherever it is. The counts are ours: [`POINTS`] is what the original
/// answered.
#[test]
fn a_minimap_pixel_off_the_map_orders_nothing() {
    let Some(mut d) = game_46080() else {
        return;
    };
    let (mut hit, mut off) = (0, Vec::new());
    let mut beyond = Vec::new();
    for y in 908..1073 {
        for x in 324..647 {
            match (d.app.on_minimap((x, y)), d.app.minimap_point(x, y)) {
                (true, p) => {
                    hit += 1;
                    if p.is_none() {
                        off.push((x, y));
                    }
                }
                (false, Some(_)) => beyond.push((x, y)),
                (false, None) => {}
            }
        }
    }
    let inside = (433, 1021);
    let edge = off[0];
    let named = d.app.minimap_at(edge).expect("a minimap is laid");
    let fed = d.app.fed.len();
    d.click(MouseButton::Right, edge.0, edge.1);
    assert_eq!(&d.app.fed[fed..], &[], "{edge:?} names {named:?}");
    d.app.minimap_look(edge);
    assert_eq!(
        (d.app.camera.loc_x as i32, d.app.camera.loc_y as i32),
        (named.0.clamp(0, 46080), named.1.clamp(0, 46080))
    );
    // Pressed at the edge and let go inside: the press's point as it is.
    d.move_to(edge.0, edge.1);
    d.press(MouseButton::Right);
    d.move_to(inside.0, inside.1);
    d.release(MouseButton::Right);
    assert_eq!(
        d.app.fed.last(),
        Some(&Event::MapRightPress {
            x0: named.0,
            y0: named.1,
            x: 24677,
            y: 39605,
        })
    );
    // Pressed inside and let go of just off the quad, on the map.
    let out = beyond[0];
    let named = d.app.minimap_point(out.0, out.1).expect("on the map");
    d.move_to(inside.0, inside.1);
    d.press(MouseButton::Right);
    d.move_to(out.0, out.1);
    d.release(MouseButton::Right);
    assert_eq!(
        d.app.fed.last(),
        Some(&Event::MapRightPress {
            x0: 24677,
            y0: 39605,
            x: named.0,
            y: named.1,
        })
    );
    // 25,210 is the original's walk on run1164 (§130); the quad's right and
    // bottom corners, both off the map, were in it until item 5576.
    assert_eq!((hit, off.len(), beyond.len()), (25210, 48, 118));
}
