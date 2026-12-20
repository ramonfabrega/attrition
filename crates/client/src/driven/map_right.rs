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
