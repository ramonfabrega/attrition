//! **The hit test as a grid** (item 5527, `docs/CLIENT_INPUT.md` §118,
//! F09): who takes each fourth pixel of the frame, the original's answer
//! beside ours. The original's is `tools/recomp/mouse_capture.py --grid 4`
//! on ten packets, `Window::get_mouse_window@00a4ede0` run whole a cell;
//! ours is [`App::hit_test`] with the packet's own game stood up: its
//! lobby off the capture's `GAME INFO` block, played to the packet's frame,
//! with the packet's selection.
//!
//! An instrument and no build: the cells that part are pinned as found,
//! both ways, so what mends one goes red here until it is pinned again.
//! Nothing is named ahead of the run: a window of the original's that
//! [`ours_for`] does not hold parts, whatever ours answers.
use super::*;
use frame::BarWindow;
use frame::resources::{Area, Button, Goods};
use std::collections::BTreeMap;

/// The grid's step, and its cells a packet.
const STEP: i32 = 4;
const CELLS: usize = 480 * 270;

/// A packet: its run, its map's directory, its frame, and what slot 0 has
/// selected on it (`select_groups`' group 0).
struct Packet {
    run: &'static str,
    map: &'static str,
    frame: i64,
    selected: Option<i16>,
    /// The recording the run plays, whose orders ours is given (item 5542).
    recording: Option<&'static str>,
    /// `IFaceResources::flags` on it (item 5560).
    strip: u32,
}

/// A city is selected: slot 0's building 2000, type `0x19e`, standing at
/// 1,200 damage of its 1,200 on both sides, for a capture to take.
static RUN1164: Packet = Packet {
    run: "1164",
    map: "map-7",
    frame: 4528,
    selected: Some(2000),
    recording: None,
    strip: 2,
};
/// Nobody is.
static RUN1575: Packet = Packet {
    run: "1575",
    map: "map-18",
    frame: 1090,
    selected: None,
    recording: None,
    strip: 2,
};
/// A citizen's panel (item 5540). The packet's group is five, by a key two
/// frames before, and the panel on its screen is the one the first key drew.
static RUN1936: Packet = Packet {
    run: "1936",
    map: "map-14",
    frame: 3294,
    selected: Some(1),
    recording: None,
    strip: 2,
};
/// A Market's: the building under a click, type `0x1b4`.
static RUN1900: Packet = Packet {
    run: "1900",
    map: "map-14",
    frame: 3294,
    selected: Some(2006),
    recording: None,
    strip: 2,
};
/// A Farm's: a finished building that makes nothing, so no cell.
static RUN1923: Packet = Packet {
    run: "1923",
    map: "map-14",
    frame: 3294,
    selected: Some(2004),
    recording: None,
    strip: 2,
};

/// run1164's line with one layout option pressed on 4510 (item 5554,
/// §124): the strip with its resources closed, `flags` 0.
static RUN2880: Packet = layout_of("2880", 0);
/// The strip with the market open beside them, `flags` 3.
static RUN2881: Packet = layout_of("2881", 3);
/// The strip with the infrastructure open, `flags` 6.
static RUN2882: Packet = layout_of("2882", 6);
/// The bar closed, `opened` 0, under a city.
static RUN2883B: Packet = layout_of("2883b", 2);
/// The bar closed and nobody selected: run1575's line, the press on 1084.
static RUN2883: Packet = Packet {
    run: "2883",
    map: "map-18",
    frame: 1090,
    selected: None,
    recording: None,
    strip: 2,
};

/// run1164's line with `OPTION_STAT_NORMAL` pressed on 4510 (item 5555,
/// §125): `stat_mode` 0, the default profile's, and the score list's two
/// lines each a spot.
static RUN2886: Packet = layout_of("2886", 2);
/// run1164's line under `VICTORY` 4: the time limit's clock over the column.
static RUN2887: Packet = layout_of("2887", 2);

/// A map of 90 cells a side (item 5576, §130), seven slots on the Huge map.
/// Its packet is frame 3152's; ours stands at the start, because nothing in
/// the map's window reads the frame and seven slots take minutes to it.
static RUN2268: Packet = Packet {
    run: "2268",
    map: "map-18",
    frame: 1,
    selected: None,
    recording: None,
    strip: 2,
};

const fn layout_of(run: &'static str, strip: u32) -> Packet {
    Packet {
        run,
        map: "map-7",
        frame: 4528,
        selected: Some(2000),
        recording: None,
        strip,
    }
}

/// What takes a cell in the original: the window's class, its parent's and
/// its rectangle on the screen, right and bottom not in.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Theirs {
    class: String,
    parent: String,
    rect: (i32, i32, i32, i32),
}

/// `MouseWindow`'s of the original's classes. `None` is a class ours has
/// no window for, whose every cell parts. A button is any button here;
/// which one is [`Tally::other`]'s.
fn ours_for(class: &str) -> Option<fn(MouseWindow) -> bool> {
    use MouseWindow::*;
    Some(match class {
        "Console" => |w| w == Console,
        "WorldMap" => |w| w == Minimap,
        // The Market's own window stands on the options' rectangle, and its
        // table is `IFaceOptions`' but for what paints it and sets it up:
        // every mouse handler is the same function (item 5540).
        "IFaceOptions" | "IFaceMarket" => |w| w == Bar(BarWindow::Options),
        "IFaceMiniMap" => |w| w == Bar(BarWindow::MiniMap),
        "IFaceSelected" => |w| w == Bar(BarWindow::Selected),
        "IFaceGarrison" => |w| w == Bar(BarWindow::Garrison),
        "IFaceWindow" => |w| w == Bar(BarWindow::Right),
        "IFaceResources" => |w| w == Bar(BarWindow::Resources),
        "IFaceButton" => |w| matches!(w, Button(_)),
        "StatWin" => |w| matches!(w, Score(_)),
        _ => return None,
    })
}

type Corners = (i32, i32, i32, i32);

fn corners(r: hud::Rect) -> Corners {
    (r.x, r.y, r.x + r.w, r.y + r.h)
}

fn label(class: &str, rect: Option<Corners>) -> String {
    match rect {
        Some((x0, y0, x1, y1)) => format!("{class} {x0},{y0},{x1},{y1}"),
        None => class.to_string(),
    }
}

fn theirs_label(t: &Theirs) -> String {
    let button = t.class == "IFaceButton";
    label(&t.class, button.then_some(t.rect))
}

fn ours_label(w: MouseWindow) -> String {
    match w {
        MouseWindow::Button(r) => label("Button", Some(corners(r))),
        MouseWindow::Bar(b) => format!("{b:?}"),
        w => format!("{w:?}"),
    }
}

/// The original's table, a window a cell, or what is missing.
fn table(run: &str) -> Result<Vec<Theirs>, String> {
    let home = std::env::var_os("HOME").unwrap_or_default();
    let path = std::path::Path::new(&home).join(format!("ron-data/mouse-capture/grid-{run}.tsv"));
    let text = std::fs::read_to_string(&path).map_err(|e| {
        format!(
            "{}: {e}; `tools/recomp/mouse_capture.py --grid 4` writes it",
            path.display()
        )
    })?;
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next().unwrap_or_default().split('\t').collect();
    let col = |n: &str| head.iter().position(|h| *h == n).expect("a column");
    let at = ["x0", "y0", "x1", "y1", "left", "top", "right", "bottom"].map(col);
    let (class, parent) = (col("class"), col("parent"));
    let mut cells = vec![None; CELLS];
    for l in lines {
        let f: Vec<&str> = l.split('\t').collect();
        let [x0, y0, x1, y1, l, t, r, b] = at.map(|i| f[i].parse::<i32>().expect("a number"));
        let who = Theirs {
            class: f[class].to_string(),
            parent: f[parent].to_string(),
            rect: (l, t, r, b),
        };
        for y in (y0..=y1).step_by(STEP as usize) {
            for x in (x0..=x1).step_by(STEP as usize) {
                let had = cells[(y / STEP * 480 + x / STEP) as usize].replace(who.clone());
                assert_eq!(had, None, "two rectangles hold ({x}, {y})");
            }
        }
    }
    Ok(cells
        .into_iter()
        .map(|c| c.expect("the rectangles cover the grid"))
        .collect())
}

/// Ours on the packet's game, frame and selection. `None` without the
/// install. A run with a table and no log is red, never skipped (item
/// 5542: three of the columns passed so, their games never stood up).
fn stood(p: &Packet) -> Option<Driver> {
    let home = std::env::var_os("HOME").unwrap_or_default();
    let dir = std::path::Path::new(&home).join(format!("ron-golden/run{}/{}", p.run, p.map));
    // A recording's playback writes its log under the second name.
    let file = ["gamelog.txt", "gamelog_p.txt"]
        .iter()
        .find_map(|n| std::fs::File::open(dir.join(n)).ok())
        .unwrap_or_else(|| panic!("no log under {}", dir.display()));
    // The block is the log's first page; the rest can be gigabytes.
    let mut head = Vec::new();
    std::io::Read::read_to_end(&mut std::io::Read::take(file, 1 << 16), &mut head)
        .expect("the log's head");
    let head = String::from_utf8_lossy(&head).replace('\r', "");
    let (block, _) = head.split_once("\nBEGIN GAME\n").expect("the block's end");
    let lobby = rondata::lobby::Lobby::parse(block).expect("a GAME INFO block");
    let mut d = Driver::page()?;
    let roster = rondata::lobby::Roster::read(&install()?).expect("the roster");
    let mut choices = rondata::lobby::Choices::blank();
    for e in rondata::lobby::events_for(&lobby, &roster) {
        choices
            .apply(&e, &roster)
            .expect("the page takes the lobby");
    }
    d.app.page.as_mut().expect("the page").choices = choices;
    d.start();
    if let Some(name) = p.recording {
        let path = std::path::Path::new(&home).join(format!("ron-golden/recordings/{name}.rcx"));
        let rec = rondata::recgame::read(&path.to_string_lossy()).expect("the recording");
        for g in &rec.packages {
            let cmds = rondata::commands::decode(&g.data).expect("a package decodes");
            d.app.world.runner.issue(&(g.frame, g.play, cmds));
        }
    }
    d.app.world.run_to(p.frame);
    assert_eq!(d.app.world.runner.frame(), p.frame);
    let t = d.app.world.runner.terrain();
    d.app.world.minimap = Some(minimap::Background {
        rgba: Vec::new(),
        extent: (
            t.width * input::TILES_PER_CELL * input::TILE,
            t.height * input::TILES_PER_CELL * input::TILE,
        ),
    });
    if let Some(o) = p.selected {
        let id = sim::observe::ObjId { who: 0, o };
        let scene = d.app.world.runner.scene(Some(0));
        let building = o >= 2000;
        let stands = if building {
            scene.buildings.iter().any(|b| b.id == id && b.active)
        } else {
            scene.units.iter().any(|u| u.id == id)
        };
        assert!(stands, "slot 0's {o} stands");
        d.app.input.selection = vec![id];
        d.app.input.building = building;
    }
    d.app.input.strip = p.strip;
    // The lanes' profile keeps the military page, and run2886 set page 0.
    d.app.input.stat_mode = match p.run {
        "2886" => frame::score::DEFAULT_MODE,
        _ => frame::score::PHOTOGRAPH_MODE,
    };
    assert_eq!(d.app.size(), Some((1920, 1080)));
    assert!(d.app.modal().is_none());
    Some(d)
}

/// The cells counted: who takes a parting one, theirs and ours; and the
/// buttons of both that are not one rectangle.
#[derive(Default)]
struct Tally {
    part: BTreeMap<(String, String), usize>,
    other: BTreeMap<(String, String), usize>,
}

/// A button's rectangle less what its own window cuts off it (item 5538):
/// the options' first row stands one above the options' window.
fn cut(who: &Theirs, theirs: &[Theirs]) -> Corners {
    let (l, t, r, b) = who.rect;
    let window = theirs.iter().find(|w| w.class == who.parent);
    let (wl, wt, wr, wb) = window.map_or(who.rect, |w| w.rect);
    (l.max(wl), t.max(wt), r.min(wr), b.min(wb))
}

fn tally(theirs: &[Theirs], ours: &[MouseWindow]) -> Tally {
    assert_eq!((theirs.len(), ours.len()), (CELLS, CELLS));
    let mut t = Tally::default();
    for (who, &w) in theirs.iter().zip(ours) {
        let key = || (theirs_label(who), ours_label(w));
        if !ours_for(&who.class).is_some_and(|same| same(w)) {
            *t.part.entry(key()).or_default() += 1;
        } else if let MouseWindow::Button(r) = w
            && corners(r) != cut(who, theirs)
        {
            *t.other.entry(key()).or_default() += 1;
        }
    }
    t
}

/// [`App::hit_test`] at every cell, in three bands at once: an `App` is no
/// `Sync`, so each band stands its own game up.
fn walk(p: &'static Packet) -> Option<Vec<MouseWindow>> {
    let band = CELLS.div_ceil(3);
    let bands: Vec<_> = (0..CELLS)
        .step_by(band)
        .map(|from| {
            std::thread::spawn(move || {
                let d = stood(p)?;
                let cells = from..(from + band).min(CELLS);
                let at = |i: usize| (i as i32 % 480 * STEP, i as i32 / 480 * STEP);
                Some(cells.map(|i| d.app.hit_test(at(i))).collect::<Vec<_>>())
            })
        })
        .collect();
    let mut all = Vec::with_capacity(CELLS);
    for b in bands {
        all.extend(b.join().expect("a band")?);
    }
    Some(all)
}

/// **The map's window at every pixel** (item 5576, §130), and two round it:
/// the 4 px grid steps over the quad's edges, where the maps' sizes part.
/// `mouse_capture.py --grid 1 --box 324,908,647,1072` on the two packets.
#[test]
fn the_map_s_window_at_every_pixel() {
    let home = std::env::var_os("HOME").unwrap_or_default();
    for p in [&RUN1164, &RUN2268] {
        let name = format!("ron-data/mouse-capture/map-{}.tsv", p.run);
        let Ok(text) = std::fs::read_to_string(std::path::Path::new(&home).join(&name)) else {
            println!("skipping: no {name}");
            continue;
        };
        let Some(d) = stood(p) else {
            return;
        };
        let (mut asked, mut part) = (0, BTreeMap::<(String, String), usize>::new());
        for l in text.lines().skip(1) {
            let f: Vec<&str> = l.split('\t').collect();
            let n = |i: usize| f[i].parse::<i32>().expect("a number");
            for (x, y) in (n(1)..=n(3)).flat_map(|y| (n(0)..=n(2)).map(move |x| (x, y))) {
                let w = d.app.hit_test((x, y));
                asked += 1;
                if !ours_for(f[5]).is_some_and(|same| same(w)) {
                    *part.entry((f[5].to_string(), ours_label(w))).or_default() += 1;
                }
            }
        }
        assert_eq!((asked, part), (323 * 164, BTreeMap::new()), "run{}", p.run);
    }
}

/// (the original's, ours', cells): one line a pair of windows.
type Row = (&'static str, &'static str, usize);

/// The pins hold both ways: a pair not in them, or one of theirs that no
/// longer parts, is red until it is pinned again.
fn as_found(p: &'static Packet, part: &[Row], other: &[Row]) {
    let theirs = match table(p.run) {
        Ok(t) => t,
        Err(e) => return println!("skipping: {e}"),
    };
    let Some(ours) = walk(p) else {
        return;
    };
    let t = tally(&theirs, &ours);
    for (name, got, pin) in [("part", &t.part, part), ("other", &t.other, other)] {
        let lines = |m: Vec<(&str, &str, usize)>| -> Vec<String> {
            m.iter()
                .map(|(a, b, n)| format!("(\"{a}\", \"{b}\", {n}),"))
                .collect()
        };
        let got = got.iter().map(|((a, b), n)| (a.as_str(), b.as_str(), *n));
        let (got, pin) = (lines(got.collect()), lines(pin.to_vec()));
        let new: Vec<_> = got.iter().filter(|l| !pin.contains(l)).collect();
        let gone: Vec<_> = pin.iter().filter(|l| !got.contains(l)).collect();
        assert!(
            new.is_empty() && gone.is_empty(),
            "run{} {name}: found and not pinned {new:#?}, pinned and not found {gone:#?}",
            p.run
        );
    }
}

fn cells(rows: &[Row]) -> usize {
    rows.iter().map(|r| r.2).sum()
}

/// What still parts on the five packets: nothing. The minimap's edge was the
/// last, 16 cells a packet, until item 5550 asked the quad the pixel itself.
const BOTH: [Row; 0] = [];

/// The bar closed, nobody selected: the minimap alone, at the screen's right.
const BAR_CLOSED: [Row; 20] = [
    ("Console", "Button 1754,893,1779,912", 9),
    ("Console", "Button 1782,893,1807,912", 24),
    ("Console", "Button 1810,893,1858,912", 48),
    ("Console", "Button 1861,893,1888,912", 24),
    ("Console", "Button 1873,4,1894,21", 25),
    ("Console", "Button 1891,893,1916,912", 24),
    ("Console", "Button 1894,4,1916,21", 25),
    ("Console", "Button 327,1022,374,1069", 144),
    ("Console", "Button 378,1040,410,1072", 64),
    ("Console", "Button 4,893,28,912", 24),
    ("Console", "Button 561,1040,593,1072", 64),
    ("Console", "Button 597,1022,644,1069", 132),
    ("Console", "MiniMap", 2093),
    ("Console", "Minimap", 1570),
    ("Console", "Right", 10605),
    ("IFaceMiniMap", "Button 1754,893,1779,912", 15),
    ("IFaceMiniMap", "Console", 121),
    ("IFaceMiniMap", "Right", 331),
    ("WorldMap", "Console", 8),
    ("WorldMap", "Right", 1584),
];

/// The bar closed under a city: the panels stand against the minimap, and
/// the selected one takes 61 by 39 at its corner and the console the rest.
const BAR_CLOSED_CITY: [Row; 27] = [
    ("Console", "Button 1754,893,1779,912", 9),
    ("Console", "Button 1782,893,1807,912", 24),
    ("Console", "Button 1810,893,1858,912", 48),
    ("Console", "Button 1861,893,1888,912", 24),
    ("Console", "Button 1873,4,1894,21", 25),
    ("Console", "Button 1891,893,1916,912", 24),
    ("Console", "Button 1894,4,1916,21", 25),
    ("Console", "Button 327,1022,374,1069", 144),
    ("Console", "Button 378,1040,410,1072", 64),
    ("Console", "Button 4,893,28,912", 24),
    ("Console", "Button 561,1040,593,1072", 64),
    ("Console", "Button 597,1022,644,1069", 132),
    ("Console", "Button 688,939,748,974", 135),
    ("Console", "Garrison", 1409),
    ("Console", "MiniMap", 1949),
    ("Console", "Minimap", 1570),
    ("Console", "Right", 229),
    ("Console", "Selected", 2712),
    ("IFaceGarrison", "Right", 41),
    ("IFaceGarrison", "Selected", 39),
    ("IFaceMiniMap", "Button 1754,893,1779,912", 15),
    ("IFaceMiniMap", "Console", 121),
    ("IFaceMiniMap", "Garrison", 331),
    ("IFaceSelected", "MiniMap", 144),
    ("WorldMap", "Console", 8),
    ("WorldMap", "Garrison", 1580),
    ("WorldMap", "Right", 4),
];

/// The cells that part a packet, of 129,600 each: 2,304 and 16,191 as found
/// (item 5527), before item 5538's build; the last three 148, 2,096 and 148
/// (item 5540), before the dark button was laid. Run1164's and run1900's
/// queue column was 300 and 285 more until item 5542 laid it, and each
/// packet's last 16 were the hit test's half pixel (item 5550).
const PARTING: [(&str, usize); 5] = [
    ("run1164", 0),
    ("run1575", 0),
    ("run1936", 0),
    ("run1900", 0),
    ("run1923", 0),
];

/// The two packets of item 5555 (§125), and the cells each parts by: run2887
/// 300 and 150 of a neighbour's until item 5565 gave the column its clock,
/// run2886 its two lines' 207 and 108 until item 5566 laid them (§136).
const MODES: [(&str, usize); 2] = [("run2886", 0), ("run2887", 0)];

/// The same under the four layout options (item 5554, §124): the strip's
/// three were 963, 1,726 and 587 until item 5560 held its flags, and the
/// market's 384 more until item 5561 laid its eight buttons; the closed
/// bar's two are as found.
const LAYOUTS: [(&str, usize); 5] = [
    ("run2880", 0),
    ("run2881", 0),
    ("run2882", 0),
    ("run2883", 16934),
    ("run2883b", 10894),
];

#[test]
fn a_city_selected_as_found() {
    as_found(&RUN1164, &BOTH, &[]);
}

#[test]
fn nobody_selected_as_found() {
    as_found(&RUN1575, &BOTH, &[]);
}

#[test]
fn a_citizen_as_found() {
    as_found(&RUN1936, &BOTH, &[]);
}

#[test]
fn a_market_as_found() {
    as_found(&RUN1900, &BOTH, &[]);
}

#[test]
fn a_farm_as_found() {
    as_found(&RUN1923, &BOTH, &[]);
}

#[test]
fn the_strip_closed_as_found() {
    as_found(&RUN2880, &BOTH, &[]);
}

#[test]
fn the_market_open_as_found() {
    as_found(&RUN2881, &BOTH, &[]);
}

#[test]
fn the_infrastructure_open_as_found() {
    as_found(&RUN2882, &BOTH, &[]);
}

#[test]
fn the_bar_closed_as_found() {
    as_found(&RUN2883, &BAR_CLOSED, &[]);
}

#[test]
fn the_bar_closed_under_a_city_as_found() {
    as_found(&RUN2883B, &BAR_CLOSED_CITY, &[]);
}

#[test]
fn the_score_list_s_lines_as_found() {
    as_found(&RUN2886, &BOTH, &[]);
}

#[test]
fn the_time_limit_s_clock_as_found() {
    as_found(&RUN2887, &BOTH, &[]);
}

/// **The strip's arithmetic is right at the layouts ours never asks for**
/// (item 5554): `ResourceLayout::adjust` at the packets' `flags` against
/// each packet's cells and its buttons' rectangles, the closed strip's one
/// and the market's eight among them.
#[test]
fn the_strip_s_rectangles_at_the_other_flags() {
    let mut art = None;
    for (run, flags) in [("2880", 0), ("2881", 3), ("2882", 6), ("2880b", 5)] {
        let theirs = match table(run) {
            Ok(t) => t,
            Err(e) => return println!("skipping: {e}"),
        };
        if art.is_none() {
            let Some(d) = stood(&RUN2880) else {
                return;
            };
            art = frame::console_frame(&d.app.world, d.app.input.player);
        }
        let strip = &art.as_ref().expect("the art").caps.as_ref();
        let r = strip
            .expect("the strip's art")
            .resources
            .adjust(6, 4, flags);
        let strips = [r.market, r.resource, r.infra];
        for (i, who) in theirs.iter().enumerate() {
            let (x, y) = (i as i32 % 480 * STEP, i as i32 / 480 * STEP);
            let ours = strips
                .iter()
                .any(|s| s.0 <= x && x < s.2 && s.1 <= y && y < s.3);
            let its = [&who.class, &who.parent].contains(&&"IFaceResources".to_string());
            assert_eq!(ours, its, "flags {flags} at ({x}, {y}): {who:?}");
        }
        let mut buttons: Vec<Corners> = theirs
            .iter()
            .filter(|t| t.class == "IFaceButton" && t.parent == "IFaceResources")
            .map(|t| t.rect)
            .collect();
        buttons.sort_unstable();
        buttons.dedup();
        let goods = Goods {
            shown: [Some((0, 0)); 6],
            cap: 0,
        };
        let strip = strip.expect("the strip's art");
        let laid = strip.resources.buttons_of(&goods, flags).into_iter();
        let mut ours: Vec<_> = laid.map(|b| b.1).collect();
        ours.sort_unstable();
        assert_eq!(ours, buttons, "flags {flags}");
        // Where run2880b's third button was left, hidden, by the click that
        // closed the resources: it had stood under `flags` 7.
        let all = strip.resources.adjust(6, 4, 7);
        assert_eq!(all.infra_button, (302, 24, 313, 143));
    }
}

/// The score list's own table (`tools/recomp/score_list.py`), or why it is
/// not read.
pub(crate) fn score_table() -> Result<String, String> {
    let home = std::env::var_os("HOME").unwrap_or_default();
    let path = std::path::Path::new(&home).join("ron-data/score-list/page0.tsv");
    let why = |e| {
        format!(
            "{}: {e}; `tools/recomp/score_list.py` writes it",
            path.display()
        )
    };
    std::fs::read_to_string(&path).map_err(why)
}

/// **Each line's rectangle is the original's to the pixel** (item 5566,
/// §136): the left edge is the measured text's, the wonder's icon in it.
/// Theirs is `StatWin`'s `Spot` list as run2886's packet holds it.
#[test]
fn the_score_list_s_rectangles_are_run2886_s() {
    let table = match score_table() {
        Ok(t) => t,
        Err(e) => return println!("skipping: {e}"),
    };
    let theirs: Vec<(usize, Corners)> = table
        .lines()
        .filter_map(|l| l.strip_prefix("run2886\theld\t"))
        .map(|l| {
            let n: Vec<i32> = l
                .split('\t')
                .map(|v| v.parse().expect("a number"))
                .collect();
            (n[0] as usize, (n[2], n[3], n[4], n[5]))
        })
        .collect();
    assert_eq!(theirs.len(), 2, "the table holds run2886's two");
    let Some(mut d) = stood(&RUN2886) else {
        return;
    };
    let laid = |d: &Driver| -> Vec<(usize, Corners)> {
        frame::score_spots(&d.app.world, &d.app.input, (1920, 1080))
            .into_iter()
            .map(|(who, r)| (who, corners(r)))
            .collect()
    };
    assert_eq!(laid(&d), theirs);
    // The military page lays none.
    d.app.input.stat_mode = frame::score::PHOTOGRAPH_MODE;
    assert_eq!(laid(&d), []);
}

/// The middle of the strip's button for `area`, as it stands.
fn strip_button(d: &Driver, area: Area) -> Option<(i32, i32)> {
    let laid = frame::strip_buttons(&d.app.world, &d.app.input);
    let (_, r) = laid.into_iter().find(|b| b.0 == Button::Toggle(area))?;
    Some((r.x + r.w / 2, r.y + r.h / 2))
}

/// **run2880b's three clicks** (item 5560, §124.5): the first button, the
/// third, then the second, each where the click before had left it, take the
/// word 2 to 3, 7 and 5; and the second again to 7. None mints an order,
/// and each takes the armed placement with it.
#[test]
fn the_strip_s_three_buttons_clicked() {
    let Some(mut d) = stood(&RUN2880) else {
        return;
    };
    let fresh = input::Input::new(0).strip;
    d.app.input.strip = fresh;
    let (minted, sounds) = (d.app.minted.len(), (d.app.feedback, d.app.collapses));
    let mut words = vec![fresh];
    for (i, area) in [Area::Market, Area::Infra, Area::Resource, Area::Resource]
        .into_iter()
        .enumerate()
    {
        let (x, y) = strip_button(&d, area).expect("shown");
        d.app.input.garrisoning = true;
        // A right click clicks it and does nothing; nor does a left press
        // let go off the button.
        d.click(MouseButton::Right, x, y);
        d.move_to(x, y);
        d.press(MouseButton::Left);
        d.move_to(900, 500);
        d.release(MouseButton::Left);
        assert_eq!(d.app.input.strip, words[i], "click {i}");
        assert!(d.app.input.garrisoning);
        d.click(MouseButton::Left, x, y);
        assert!(!d.app.input.garrisoning, "click {i} runs the common block");
        words.push(d.app.input.strip);
        if d.app.input.strip == 5 {
            let gone = [Area::Market, Area::Infra].map(|a| strip_button(&d, a));
            assert_eq!(gone, [None; 2], "hidden while the resources are closed");
        }
    }
    assert_eq!(words, [2, 3, 7, 5, 7]);
    assert_eq!(d.app.minted.len(), minted, "no order");
    let after = (d.app.feedback, d.app.collapses);
    assert_eq!(after, (sounds.0 + 4, sounds.1 + 4));
}

/// **The three entries' keys** (item 5560, §124.5): alt R, alt E and alt M,
/// the original's own (`default_keys`, and its lookup run on run1164's
/// packet), under every word. A market or an infrastructure pressed while
/// the resources are closed is left set, whatever it was. A new game opens
/// in the layout the last one was left in.
#[test]
fn the_strip_s_three_keys() {
    let Some(mut d) = stood(&RUN2880) else {
        return;
    };
    let (map, options) =
        play::keys::default_tables(&install().expect("the install")).expect("the tables");
    let keys = [
        (314, 'r', Area::Resource),
        (316, 'e', Area::Infra),
        (315, 'm', Area::Market),
    ];
    for (option, c, area) in keys {
        let e = options.iter().position(|o| *o == (option, -1));
        let whole = wholekey::ALT | c.to_ascii_uppercase() as i32;
        assert_eq!(map[e.expect("an entry")], (whole, -1), "option {option}");
        assert_eq!(wholekey::action(whole), wholekey::Action::Strip(area));
    }
    let (minted, sounds) = (d.app.minted.len(), (d.app.feedback, d.app.collapses));
    let mut pressed = |from: u32, key: &str| {
        d.app.input.strip = from;
        d.app.input.garrisoning = true;
        d.app.input.mods.alt = true;
        d.key(ch(key));
        d.app.input.mods.alt = false;
        assert!(!d.app.input.garrisoning);
        d.app.input.strip
    };
    // The word each key leaves of 0 to 7, run on run1164's packet with the
    // word poked: what `adjust_rects@00819a90` is entered with.
    let theirs = [
        ("m", [1, 1, 3, 2, 5, 5, 7, 6]),
        ("e", [4, 5, 6, 7, 4, 5, 2, 3]),
        ("r", [2, 3, 0, 1, 6, 7, 4, 5]),
    ];
    for (key, words) in theirs {
        let ours: [u32; 8] = std::array::from_fn(|from| pressed(from as u32, key));
        assert_eq!(ours, words, "alt {key}");
    }
    assert_eq!(d.app.minted.len(), minted, "no order");
    let after = (d.app.feedback, d.app.collapses);
    assert_eq!(after, (sounds.0 + 24, sounds.1 + 24));
    d.app.return_to_lobby();
    d.start();
    assert_eq!(d.app.input.strip, 5, "the next game's");
    // `stat_mode` is the profile's too: the page set here, not a fresh one's.
    let page = frame::score::PHOTOGRAPH_MODE;
    assert_eq!(d.app.input.stat_mode, page, "the next game's page");
}

/// **The picture is where the mouse finds it** (item 5560): under each word,
/// what the box draws stands inside the strip's three windows and reaches
/// their right side, and every button that shows is drawn, but for the open
/// market's sales and purchases (parked 5561a). Closed, the
/// infrastructure's 16 columns take the mouse and draw nothing, for
/// `draw_infra_area@00818270` returns there. No pixel is compared with the
/// original's here.
#[test]
fn the_strip_is_drawn_where_it_is_hit() {
    let Some(mut d) = stood(&RUN2880) else {
        return;
    };
    let size = (1920, 1080);
    let who = d.app.input.player;
    let frame = frame::console_frame(&d.app.world, who).expect("the art");
    for (flags, right, ink, buttons) in [
        (0, 131, 115, 1),
        (2, 147, 147, 3),
        (3, 250, 250, 3 + 8),
        (5, 131, 115, 1),
        (6, 213, 213, 3),
    ] {
        d.app.input.strip = flags;
        let figures = frame::cap_figures(&d.app.world, who, flags);
        let (box_, at) = frame.resource_box(figures).expect("it composes");
        let drawn = |x: i32, y: i32| {
            let (x, y) = (x - at.0, y - at.1);
            let inside = x >= 0 && y >= 0 && (x as usize) < box_.w && (y as usize) < box_.h;
            inside && box_.rgba[(y as usize * box_.w + x as usize) * 4 + 3] > 0
        };
        let strips: Vec<_> = frame::bar_windows(&d.app.world, &d.app.input, size)
            .into_iter()
            .filter(|(w, _)| *w == BarWindow::Resources)
            .map(|(_, r)| r)
            .collect();
        let edge = strips.iter().map(|r| r.x + r.w).max();
        assert_eq!(edge, Some(right), "flags {flags}");
        let laid = frame::strip_buttons(&d.app.world, &d.app.input);
        assert_eq!(laid.len(), buttons, "flags {flags}");
        let mut last = 0;
        for y in 0..200 {
            for x in 0..320 {
                if drawn(x, y) {
                    let held = strips.iter().any(|r| r.contains(x, y));
                    assert!(held, "flags {flags}: ({x}, {y}) is drawn on the world");
                    last = last.max(x + 1);
                }
            }
        }
        assert_eq!(last, ink, "flags {flags}: the picture's edge");
        for (area, r) in laid {
            let middle = (r.x + r.w / 2, r.y + r.h / 2);
            let toggle = matches!(area, Button::Toggle(_));
            assert_eq!(drawn(middle.0, middle.1), toggle, "flags {flags}: {area:?}");
            assert_eq!(d.app.hit_test(middle), MouseWindow::Button(r));
        }
    }
}

/// The strip's sales and purchases as they stand: the good, whether it
/// buys, its rectangle, and whether it is lit.
fn trades(d: &Driver) -> Vec<(usize, bool, hud::Rect, bool)> {
    let who = d.app.input.player;
    let scene = d.app.world.runner.scene(Some(who));
    frame::strip_buttons(&d.app.world, &d.app.input)
        .into_iter()
        .filter_map(|(b, r)| match b {
            Button::Trade { good, buy } => {
                Some((good, buy, r, input::strip_trades(&scene, who, good, buy)))
            }
            Button::Toggle(_) => None,
        })
        .collect()
}

/// **The open market's buttons sell and buy** (item 5561, §135), against
/// `tools/recomp/market_buttons.py` on run1900's packet: its leader has a
/// Market and three goods to trade, so six buttons. Each one under each
/// modifier leaves the package the original's handler does; and with the
/// stockpile set, each is lit or dark as `update_visibility@0081ba60`
/// leaves it. A click runs `exec`'s common block, and needs no selection.
#[test]
fn the_open_market_sells_and_buys() {
    let Some(mut d) = stood(&RUN1900) else {
        return;
    };
    d.app.input.strip = 3;
    d.app.input.selection.clear();
    let who = d.app.input.player as usize;
    let scene = d.app.world.runner.scene(Some(who as u8));
    let leader = scene.leaders.iter().find(|l| l.who as usize == who);
    let leader = leader.expect("the person");
    assert_eq!(leader.bucket, [20292, 20511, 20073, 10000, 20000, 0]);
    let offer = [(97, 77), (99, 83), (90, 71)].map(Some);
    let [food, timber, metal] = offer;
    assert_eq!(leader.market, [food, timber, None, None, metal, None]);
    let row = |buy| [0, 1, 4].map(|good| (good, buy));
    let laid: Vec<_> = trades(&d).iter().map(|t| (t.0, t.1)).collect();
    assert_eq!(laid, [row(true), row(false)].concat());

    // The package: the option's command, slot 0, the good, the flags.
    let pressed = [
        (false, false, 0),
        (true, false, 1),
        (false, true, 2),
        (true, true, 2),
    ];
    for (good, buy, r, lit) in trades(&d) {
        assert!(lit, "{good} {buy}");
        let at = (r.x + r.w / 2, r.y + r.h / 2);
        assert_eq!(d.app.hit_test(at), MouseWindow::Button(r));
        for (shift, alt, flags) in pressed {
            let (minted, feedback) = (d.app.minted.len(), d.app.feedback);
            d.app.input.garrisoning = true;
            d.app.input.mods = input::Mods {
                shift,
                alt,
                ctrl: false,
            };
            d.click(MouseButton::Right, at.0, at.1);
            assert_eq!(d.app.minted.len(), minted, "a right click");
            d.click(MouseButton::Left, at.0, at.1);
            d.app.input.mods = input::Mods::default();
            let [(_, 0, cmds)] = &d.app.minted[minted..] else {
                panic!("{good} {buy} {flags}: {:?}", &d.app.minted[minted..]);
            };
            let mut theirs = vec![if buy { 0x2e } else { 0x2f }];
            for v in [0, good as i32, flags] {
                theirs.extend(i32::to_le_bytes(v));
            }
            let ours = rondata::commands::encode(cmds);
            assert_eq!(ours, theirs, "{good} {buy} {flags}");
            assert_eq!(d.app.feedback, feedback + 1);
            assert!(!d.app.input.garrisoning, "the common block");
        }
    }

    // Lit: (the stockpile, the sales, the purchases) of food, timber, metal.
    let (all, none) = ([true; 3], [false; 3]);
    let wealth = |w| [5000, 5000, w, 5000, 5000, 5000];
    for (stock, sales, purchases) in [
        ([99; 6], none, all),
        ([100; 6], all, all),
        (wealth(89), all, none),
        (wealth(90), all, [false, false, true]),
        (wealth(97), all, [true, false, true]),
        (wealth(98), all, [true, false, true]),
    ] {
        d.app.world.runner.sim_mut_for_a_test().economy.ledgers[who].bucket = stock;
        let lit: Vec<_> = trades(&d).iter().map(|t| t.3).collect();
        assert_eq!(lit, [purchases, sales].concat(), "{stock:?}");
    }
    // Lit at the press and dark at the release is no click.
    let (_, _, r, _) = trades(&d)[0];
    let minted = d.app.minted.len();
    d.move_to(r.x + 1, r.y + 1);
    d.press(MouseButton::Left);
    d.app.world.runner.sim_mut_for_a_test().economy.ledgers[who].bucket = wealth(0);
    d.release(MouseButton::Left);
    assert_eq!(d.app.minted.len(), minted);
}

/// **A dark one is a button and does nothing** (item 5561, §135): run2881's
/// leader has no Market, and `update_visibility` leaves all eight disabled.
/// The press is the button's, never the world's.
#[test]
fn the_open_market_without_a_market_is_dark() {
    let Some(mut d) = stood(&RUN2881) else {
        return;
    };
    let laid = trades(&d);
    assert_eq!(laid.len(), 8);
    let before = (d.app.minted.len(), d.app.feedback, d.app.fed.len());
    let held = d.app.input.selection.clone();
    assert!(!held.is_empty());
    d.app.input.garrisoning = true;
    for (good, buy, r, lit) in laid {
        assert!(!lit, "{good} {buy}");
        let at = (r.x + r.w / 2, r.y + r.h / 2);
        assert_eq!(d.app.hit_test(at), MouseWindow::Button(r));
        d.click(MouseButton::Left, at.0, at.1);
        d.click(MouseButton::Right, at.0, at.1);
    }
    assert_eq!(
        (d.app.minted.len(), d.app.feedback, d.app.fed.len()),
        before
    );
    assert_eq!(d.app.input.selection, held);
    assert!(d.app.input.garrisoning);
}

#[test]
fn the_count_is_the_rows() {
    let both = cells(&BOTH);
    assert_eq!(PARTING.map(|p| p.1), [both; 5]);
    let layouts = [
        cells(&BOTH),
        cells(&BOTH),
        cells(&BOTH),
        cells(&BAR_CLOSED),
        cells(&BAR_CLOSED_CITY),
    ];
    assert_eq!(LAYOUTS.map(|p| p.1), layouts);
    let modes = [cells(&BOTH), cells(&BOTH)];
    assert_eq!(MODES.map(|p| p.1), modes);
}

/// The four longest columns the packets hold between them (item 5542,
/// `tools/recomp/column.py`'s table): the wrap, the timers' top, the
/// sites and the Libraries' finals.
static COLUMNS: [Packet; 4] = [
    column_of("2268", "map-18", 3152, Some("item5103-row132-24000")),
    column_of("2230", "map-7", 2636, Some("item5103-row052-24000")),
    column_of("1852", "map-7", 4582, Some("item4566-row133-12000")),
    column_of("854", "map-18", 3301, None),
];

const fn column_of(
    run: &'static str,
    map: &'static str,
    frame: i64,
    recording: Option<&'static str>,
) -> Packet {
    Packet {
        run,
        map,
        frame,
        selected: None,
        recording,
        strip: 2,
    }
}

/// A button of the column: its corners, and (whose, the building, the
/// type; -1 for a site), the type a `TypeIndex` in the table and a tree
/// id once compared.
type Laid = (Corners, (i64, i64, i64));

/// A disband's type in [`Laid`], for it has no tree id.
const DISBAND: i64 = -2;

/// The original's column on a packet, off `column.tsv`.
fn columns_table(run: &str) -> Result<Vec<Laid>, String> {
    let home = std::env::var_os("HOME").unwrap_or_default();
    let path = std::path::Path::new(&home).join("ron-data/mouse-capture/column.tsv");
    let text = std::fs::read_to_string(&path).map_err(|e| {
        format!(
            "{}: {e}; `tools/recomp/column.py` writes it",
            path.display()
        )
    })?;
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next().unwrap_or_default().split('\t').collect();
    let col = |n: &str| head.iter().position(|h| *h == n).expect("a column");
    let at = ["left", "top", "right", "bottom", "who", "object", "type"].map(col);
    let name = format!("run{run}");
    Ok(lines
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .filter(|f| f[0] == name)
        .map(|f| {
            let [l, t, r, b, who, o, ty] = at.map(|i| f[i].parse::<i64>().expect("a number"));
            let corner = |v: i64| v as i32;
            ((corner(l), corner(t), corner(r), corner(b)), (who, o, ty))
        })
        .collect())
}

/// A leader's sites in one order on both sides: the original's list is in
/// its own (§118.6), and ours goes by index.
fn by_index(v: &[Laid]) -> Vec<(i64, i64, i64)> {
    let mut v: Vec<_> = v.iter().map(|l| l.1).collect();
    for run in v.chunk_by_mut(|a, b| a.0 == b.0 && a.2 == -1 && b.2 == -1) {
        run.sort_unstable();
    }
    v
}

fn the_column_of(p: &'static Packet) {
    if let Err(e) = columns_table(p.run) {
        return println!("skipping: {e}");
    }
    let Some(d) = stood(p) else {
        return;
    };
    column_equal(p.run, &d, d.app.world.runner.sim(), d.app.input.player);
}

/// The original's column on `run`'s packet against ours on `game`, for
/// `seat`; `d` lends the names and the preferences.
fn column_equal(run: &str, d: &Driver, game: &sim::Sim, seat: sim::Player) {
    let mut theirs = columns_table(run).expect("the table was read");
    assert!(!theirs.is_empty(), "run{run} has a column");
    let prefs = d.app.input.prefs.prefs;
    for (_, (_, _, ty)) in theirs.iter_mut().filter(|l| l.1.2 != -1) {
        let index = *ty as i32;
        *ty = match d.app.world.names.tree_id_of_type_index(index) {
            _ if index == sim::cities::queue_disband::DISBAND => DISBAND,
            Some(t) => t as i64,
            None => panic!("run{}: no tree id for type {index}", run),
        };
    }
    let ours: Vec<Laid> = frame::column::laid(game, seat, prefs, 1920)
        .into_iter()
        .map(|(e, r)| {
            let ty = match e.what {
                frame::column::What::Site => -1,
                frame::column::What::Type(t) => t as i64,
                frame::column::What::Disband => DISBAND,
            };
            (corners(r), (e.who.into(), e.o.into(), ty))
        })
        .collect();
    let who = (by_index(&theirs), by_index(&ours));
    assert_eq!(who.0, who.1, "run{}: who is in it", run);
    let at = |v: &[Laid]| v.iter().map(|l| l.0).collect::<Vec<_>>();
    assert_eq!(at(&theirs), at(&ours), "run{}: where", run);
}

#[test]
fn a_column_of_thirty_four() {
    the_column_of(&COLUMNS[0]);
}

#[test]
fn a_column_of_sixteen() {
    the_column_of(&COLUMNS[1]);
}

#[test]
fn a_column_under_timers() {
    the_column_of(&COLUMNS[2]);
}

#[test]
fn a_column_under_the_rush_rules_line() {
    the_column_of(&COLUMNS[3]);
}

/// The 2017 sample (`docs/RECGAME.md` §7), one game of four packets, its
/// person at leader 3.
const SAMPLE: &str = "external-recgames/seifer008 - Toughest AI 4 v 1.rcx";

/// An entry of the seat's queues: the building, the `TypeIndex`, and
/// whether the seat has it already.
type Queued = (i16, i32, bool);

/// The seat's queues on each packet, off `column.py --queues`: what the
/// column has to leave out, 18 entries of 23.
const QUEUES: [(&str, i64, &[Queued]); 5] = [
    ("870", 901, &[(2007, 170, true), (2007, 75, false)]),
    (
        "1823",
        7934,
        &[
            (2005, 553, false),
            (2010, 50, true),
            (2010, 50, true),
            (2010, 50, true),
            (2035, 52, true),
            (2037, 50, true),
            (2037, 50, true),
            (2042, 227, true),
            (2042, 187, true),
        ],
    ),
    (
        "1827",
        10206,
        &[(2019, 50, true), (2047, 583, false), (2047, 58, true)],
    ),
    ("1844", 11687, &[(2005, 546, false), (2045, 63, true)]),
    (
        "1857b",
        17341,
        &[
            (2005, 576, false),
            (2008, 99, true),
            (2041, 99, true),
            (2042, 230, true),
            (2042, 230, true),
            (2056, 230, true),
            (2056, 230, true),
        ],
    ),
];

/// The packets' lobby off its log's own `GAME INFO` block, on frame 0 and not
/// through the page: the page seats leader `n` in slot `n`, where the
/// sample's slot 0 is leader 3, and opens on frame 1, past run870's `!ai off`.
fn unplayed(log: &str) -> Option<(Driver, rondata::load::Loaded, rondata::free::FreeRunner)> {
    let d = Driver::page()?;
    let install = rondata::Install::new(install()?);
    let loaded = rondata::load::load(&install).expect("the install loads");
    let home = std::env::var_os("HOME").unwrap_or_default();
    let log = std::path::Path::new(&home).join("ron-golden").join(log);
    let game = rondata::free::FreeRunner::from_lobby(&loaded, &log, sim::Tuning::RON)
        .unwrap_or_else(|e| panic!("{}: {e}", log.display()));
    assert_eq!(game.frame(), 0);
    Some((d, loaded, game))
}

/// The seat's queues are the packet's, so there is something to leave out,
/// and then the column is.
fn left_out(row: (&str, i64, &[Queued]), d: &Driver, game: &sim::Sim, seat: sim::Player) {
    let (run, frame, queues) = row;
    assert_eq!(game.frame, frame);
    let own = |b: &&sim::cities::building::Building| b.alive && b.owner == seat;
    let mut own: Vec<_> = game.buildings.iter().filter(own).collect();
    own.sort_by_key(|b| b.index);
    let queued = own
        .iter()
        .flat_map(|b| b.queue.items.iter().map(|i| (b.index, i)));
    let ours: Vec<_> = queued
        .map(|(o, i)| {
            let unit = || game.tables.unit_types.get(i.ty).and_then(|u| u.tree);
            let t = i.tech.or_else(unit).expect("a type");
            (o, t, game.tech[usize::from(seat)].tech[t])
        })
        .collect();
    let tree = |ty| d.app.world.names.tree_id_of_type_index(ty).expect("a type");
    let theirs: Vec<_> = queues.iter().map(|q| (q.0, tree(q.1), q.2)).collect();
    assert_eq!(theirs, ours, "run{run}: the seat's queues");
    column_equal(run, d, game, seat);
}

/// Run870 (item 5553): Special Forces the seat has already, in training at a
/// Barracks, and a unit's upgrade behind them. A console's game: its script
/// is staged as the chapters' walks stage it.
#[test]
fn a_column_less_the_unit_in_training() {
    if let Err(e) = columns_table(QUEUES[0].0) {
        return println!("skipping: {e}");
    }
    let Some((d, loaded, game)) = unplayed("run870/map-14/gamelog.txt") else {
        return;
    };
    let home = std::env::var_os("HOME").unwrap_or_default();
    let path = std::path::Path::new(&home).join("ron-golden/run870/map-14/rontrace.cmd");
    let mut script = rondata::golden::Script::read(&path).expect("the script");
    let mut built = game.built_for_a_test();
    while built.sim.frame < QUEUES[0].1 {
        script.stage(built.sim.frame, &mut built, &loaded);
        built.tick();
    }
    left_out(QUEUES[0], &d, &built.sim, 0);
}

/// The sample's four packets: a tech or an age of the person's own beside
/// what they train, 17 entries of the 21 left out.
#[test]
fn a_person_s_columns_less_what_they_train() {
    if let Err(e) = columns_table(QUEUES[1].0) {
        return println!("skipping: {e}");
    }
    let Some((d, _, game)) = unplayed("run1823/map-7/gamelog_p.txt") else {
        return;
    };
    let path = install().expect("an install").join(SAMPLE);
    let rec = rondata::recgame::read(&path.to_string_lossy()).expect("the sample");
    let mut game = game.with_stream(rondata::input::Stream::pump(&rec));
    for row in &QUEUES[1..] {
        while game.frame() < row.1 {
            game.step();
        }
        left_out(*row, &d, game.sim(), 3);
    }
}
