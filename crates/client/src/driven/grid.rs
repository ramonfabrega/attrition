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
pub(super) struct Packet {
    pub(super) run: &'static str,
    pub(super) map: &'static str,
    pub(super) frame: i64,
    pub(super) selected: Option<i16>,
    /// The recording the run plays, whose orders ours is given (item 5542).
    pub(super) recording: Option<&'static str>,
    /// `IFaceResources::flags` on it (item 5560).
    pub(super) strip: u32,
    /// `IFaceMainBase::opened` is 0 on it (item 5562).
    pub(super) closed: bool,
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
    closed: false,
};
/// Nobody is.
static RUN1575: Packet = Packet {
    run: "1575",
    map: "map-18",
    frame: 1090,
    selected: None,
    recording: None,
    strip: 2,
    closed: false,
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
    closed: false,
};
/// A Market's: the building under a click, type `0x1b4`.
static RUN1900: Packet = Packet {
    run: "1900",
    map: "map-14",
    frame: 3294,
    selected: Some(2006),
    recording: None,
    strip: 2,
    closed: false,
};
/// A Farm's: a finished building that makes nothing, so no cell.
static RUN1923: Packet = Packet {
    run: "1923",
    map: "map-14",
    frame: 3294,
    selected: Some(2004),
    recording: None,
    strip: 2,
    closed: false,
};

/// run1164's line with one layout option pressed on 4510 (item 5554,
/// §124): the strip with its resources closed, `flags` 0.
static RUN2880: Packet = layout_of("2880", 0);
/// The strip with the market open beside them, `flags` 3.
static RUN2881: Packet = layout_of("2881", 3);
/// The strip with the infrastructure open, `flags` 6.
static RUN2882: Packet = layout_of("2882", 6);
/// The bar closed, `opened` 0, under a city.
static RUN2883B: Packet = Packet {
    closed: true,
    ..layout_of("2883b", 2)
};
/// The bar closed and nobody selected: run1575's line, the press on 1084.
static RUN2883: Packet = Packet {
    run: "2883",
    map: "map-18",
    frame: 1090,
    selected: None,
    recording: None,
    strip: 2,
    closed: true,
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
    closed: false,
};

const fn layout_of(run: &'static str, strip: u32) -> Packet {
    Packet {
        run,
        map: "map-7",
        frame: 4528,
        selected: Some(2000),
        recording: None,
        strip,
        closed: false,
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
    stood_with(p, &[])
}

/// [`stood`], ours given `orders` too: a coverage run's own (item 5608).
pub(super) fn stood_with(p: &Packet, orders: &[rondata::recgame::Order]) -> Option<Driver> {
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
    for o in orders {
        d.app.world.runner.issue(o);
    }
    // The frames short of the last go by the game alone (item 5771):
    // `World::run_to` also eases every figure's tilt a frame from
    // `EASE_FROM` on, which is what the models are drawn by. Nothing asked
    // here draws one, and run2365's 1,757 eased frames were 9 parts in 10
    // of its stage. The last goes by `run_to`, for its places and its pings.
    let eased = std::env::var_os("OLD_EASE").is_some();
    while !eased && d.app.world.runner.frame() + 1 < p.frame {
        d.app.world.runner.step();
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
    d.app.input.bar_closed = p.closed;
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

/// The box's first and last column and row, the last in.
const MAP_BOX: [i32; 4] = [324, 908, 646, 1071];

/// [`MAP_BOX`]'s rows `rows` on `p`: every pixel of them asked once.
fn the_map_s_window_at(p: &'static Packet, rows: std::ops::Range<i32>) {
    let home = std::env::var_os("HOME").unwrap_or_default();
    let name = format!("ron-data/mouse-capture/map-{}.tsv", p.run);
    let Ok(text) = std::fs::read_to_string(std::path::Path::new(&home).join(&name)) else {
        return println!("skipping: no {name}");
    };
    let Some(d) = stood(p) else {
        return;
    };
    let (mut asked, mut part) = (0, BTreeMap::<(String, String), usize>::new());
    for l in text.lines().skip(1) {
        let f: Vec<&str> = l.split('\t').collect();
        let n = |i: usize| f[i].parse::<i32>().expect("a number");
        let own = n(1).max(rows.start)..(n(3) + 1).min(rows.end);
        for (x, y) in own.flat_map(|y| (n(0)..=n(2)).map(move |x| (x, y))) {
            let w = d.app.hit_test((x, y));
            asked += 1;
            if !ours_for(f[5]).is_some_and(|same| same(w)) {
                *part.entry((f[5].to_string(), ours_label(w))).or_default() += 1;
            }
        }
    }
    let [left, _, right, _] = MAP_BOX;
    let whole = (right - left + 1) * (rows.end - rows.start);
    assert_eq!(
        (asked, part),
        (whole, BTreeMap::new()),
        "run{} rows {rows:?}",
        p.run
    );
}

/// The map's window in parts, a test each (item 5771), off one table: a part
/// taken out of it leaves its rows to nobody, and
/// [`the_map_s_parts_are_the_whole_box`] is red.
macro_rules! map_parts {
    ($($name:ident: $p:ident, $rows:expr;)*) => {
        static MAP_PARTS: &[(&Packet, std::ops::Range<i32>)] = &[$((&$p, $rows)),*];
        $(#[test]
        fn $name() {
            the_map_s_window_at(&$p, $rows);
        })*
    };
}

// **The map's window at every pixel** (item 5576, §130), and two round it:
// the 4 px grid steps over the quad's edges, where the maps' sizes part.
// `mouse_capture.py --grid 1 --box 324,908,647,1072` on the two packets.
map_parts! {
    the_map_s_window_on_run1164_rows_908_to_989: RUN1164, 908..990;
    the_map_s_window_on_run1164_rows_990_to_1071: RUN1164, 990..1072;
    the_map_s_window_on_run2268_rows_908_to_948: RUN2268, 908..949;
    the_map_s_window_on_run2268_rows_949_to_989: RUN2268, 949..990;
    the_map_s_window_on_run2268_rows_990_to_1030: RUN2268, 990..1031;
    the_map_s_window_on_run2268_rows_1031_to_1071: RUN2268, 1031..1072;
}

/// The parts ask 323 × 164 pixels a packet, no row twice and none left out.
#[test]
fn the_map_s_parts_are_the_whole_box() {
    let [left, top, right, bottom] = MAP_BOX;
    assert_eq!((right - left + 1, bottom - top + 1), (323, 164));
    for run in ["1164", "2268"] {
        let of = MAP_PARTS.iter().filter(|(p, _)| p.run == run);
        let rows: Vec<i32> = of.flat_map(|(_, rows)| rows.clone()).collect();
        assert_eq!(rows, (top..=bottom).collect::<Vec<_>>(), "run{run}");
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
/// bar's two were 16,934 and 10,894 until item 5562 held `opened`.
const LAYOUTS: [(&str, usize); 5] = [
    ("run2880", 0),
    ("run2881", 0),
    ("run2882", 0),
    ("run2883", 0),
    ("run2883b", 0),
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
    as_found(&RUN2883, &BOTH, &[]);
}

#[test]
fn the_bar_closed_under_a_city_as_found() {
    as_found(&RUN2883B, &BOTH, &[]);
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
            prices: [None; 6],
            gatherers: [(0, 0); 6],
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
    score_table_of("page0.tsv")
}

/// Its `--rules` table (item 5648, §149), or `page0.tsv`.
pub(crate) fn score_table_of(name: &str) -> Result<String, String> {
    let home = std::env::var_os("HOME").unwrap_or_default();
    let path = std::path::Path::new(&home)
        .join("ron-data/score-list")
        .join(name);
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
            .map(|(of, r)| match of {
                frame::score::Spot::Leader(who) => (who, corners(r)),
                _ => panic!("a leader's line: {of:?}"),
            })
            .collect()
    };
    assert_eq!(laid(&d), theirs);
    // The military page lays none.
    d.app.input.stat_mode = frame::score::PHOTOGRAPH_MODE;
    assert_eq!(laid(&d), []);
}

/// **The list's rules off our own game** (item 5648, §149): a leader who
/// resigned keeps its letter where a routed one's goes, so each line's
/// rectangle is one letter wider; and the order is the land's in cells under
/// `victory` 7 and the team times its income under 8.
#[test]
fn the_score_list_asks_how_a_leader_left_and_the_raw_land() {
    let laid = |d: &Driver| -> Vec<(usize, Corners)> {
        let lines = frame::score_spots(&d.app.world, &d.app.input, (1920, 1080));
        let who = |of| match of {
            frame::score::Spot::Leader(who) => who,
            _ => panic!("a leader's line: {of:?}"),
        };
        lines
            .into_iter()
            .map(|(of, r)| (who(of), corners(r)))
            .collect()
    };
    let lefts = |d: &Driver| laid(d).iter().map(|l| l.1.0).collect::<Vec<_>>();
    let mut wide = Vec::new();
    for resigns in [true, false] {
        let Some(mut d) = stood(&RUN2886) else {
            return;
        };
        d.app.world.runner.sim_mut_for_a_test().ai.lobby.team_style = 0;
        let before = lefts(&d);
        let sim = d.app.world.runner.sim_mut_for_a_test();
        match resigns {
            true => sim.resign(1),
            false => sim.defeat(1, 0, None, false),
        }
        assert!(sim.leaders.defeated[1]);
        let after = lefts(&d);
        let moved = before.iter().zip(&after).map(|(b, a)| a - b);
        wide.push(moved.collect::<Vec<_>>());
    }
    let letter = wide[1][0];
    assert!(letter > 0, "a routed leader's letter goes: {wide:?}");
    assert_eq!(wide, [vec![0, 0], vec![letter, letter]]);

    let Some(mut d) = stood(&RUN2886) else {
        return;
    };
    // The lowest line is the first laid.
    let top = |d: &Driver| laid(d).last().expect("a line").0;
    let sim = d.app.world.runner.sim_mut_for_a_test();
    let quarter = sim.land_size() / 4;
    sim.ai.lobby.victory = 7;
    for more in [0, 1] {
        let sim = d.app.world.runner.sim_mut_for_a_test();
        for w in [0, 1] {
            sim.economy.holdings[w].territory = quarter + i32::from(w == more);
        }
        assert_eq!(top(&d), more, "one cell more");
    }
    let sim = d.app.world.runner.sim_mut_for_a_test();
    sim.ai.lobby.victory = 8;
    sim.economy.ledgers[0].income = [16_000; 6];
    let earns = [0, 1].map(|w| sim.mean_income(w));
    assert!(earns[0] > earns[1] && earns[1] > 0, "{earns:?}");
    assert_eq!((sim.get_team(0), sim.get_team(1)), (0, 1));
    assert_eq!(top(&d), 1, "team 0's income counts for nothing");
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

/// **Alt shift 1 to 9 set the score list's page and show it, alt shift 0
/// hides it and keeps the page** (item 5589, §137.1): the pages are the
/// original's, run on run1164's packet through its own window
/// (`tools/recomp/stat_keys.py`), not the keys' order. Each press is the
/// feedback, the common block and `S_PREF_CHANGE`, and no order, and does
/// the same in a decided game. A hidden list lays no line and takes no
/// mouse; the next game opens as this one was left.
#[test]
fn the_score_list_s_ten_keys() {
    let Some(mut d) = stood(&RUN1164) else {
        return;
    };
    let (map, options) =
        play::keys::default_tables(&install().expect("the install")).expect("the tables");
    for (option, &(entry, whole, page)) in (135..).zip(&wholekey::STATS) {
        assert_eq!((map[entry], options[entry]), ((whole, -1), (option, -1)));
        assert_eq!(wholekey::action(whole), wholekey::Action::Stats(page));
    }
    let size = (1920, 1080);
    let drawn = |d: &Driver| {
        let f = frame::console_frame(&d.app.world, 0).expect("the console's frame");
        let layers = frame::score_layers(&f, &d.app.world, &d.app.input, size);
        let spots = frame::score_spots(&d.app.world, &d.app.input, size);
        (
            layers.iter().map(|l| l.pos.len()).sum::<usize>(),
            spots.len(),
        )
    };
    let theirs = [
        ("2", 2),
        ("3", 3),
        ("4", 1),
        ("5", 4),
        ("6", 5),
        ("7", 6),
        ("8", 7),
        ("9", 8),
        ("1", 0),
    ];
    let sounds = |d: &Driver| (d.app.feedback, d.app.pref_changes, d.app.minted.len());
    for decided in [false, true] {
        let sim = d.app.world.runner.sim_mut_for_a_test();
        sim.leaders.victory_checked = decided;
        let mut pressed = |key: &str, hidden: bool| {
            d.app.input.stats_hidden = hidden;
            d.app.input.garrisoning = true;
            let from = sounds(&d);
            (d.app.input.mods.alt, d.app.input.mods.shift) = (true, true);
            d.key(ch(key));
            (d.app.input.mods.alt, d.app.input.mods.shift) = (false, false);
            assert!(!d.app.input.garrisoning, "the common block");
            assert_eq!(sounds(&d), (from.0 + 1, from.1 + 1, from.2), "{key}");
            (d.app.input.stat_mode, d.app.input.stats_hidden)
        };
        for hidden in [false, true] {
            let ours = theirs.map(|(key, _)| (key, pressed(key, hidden)));
            assert_eq!(ours, theirs.map(|(key, page)| (key, (page, false))));
        }
        // Page 0's list, then hidden: nothing drawn and nothing under the
        // mouse, and the page is 0 still; hidden again it stays so.
        assert_eq!(pressed("0", false), (0, true));
        assert_eq!(pressed("0", true), (0, true));
        assert_eq!(drawn(&d), (0, 0), "hidden");
        d.app.input.stats_hidden = false;
        let page = drawn(&d);
        assert!(page.0 > 0 && page.1 == 2, "shown: {page:?}");
        assert_eq!(d.app.input.stat_mode, 0);
    }
    d.app
        .world
        .runner
        .sim_mut_for_a_test()
        .leaders
        .victory_checked = false;
    (d.app.input.stat_mode, d.app.input.stats_hidden) = (1, true);
    assert_eq!(drawn(&d), (0, 0), "the military page hidden");
    d.app.return_to_lobby();
    d.start();
    let kept = (d.app.input.stat_mode, d.app.input.stats_hidden);
    assert_eq!(kept, (1, true), "the next game's");
}

/// **F12 and shift F12 step the score list's page, and the step that wraps
/// hides the list** (item 5620, §137.1; options 123 and 124): the original's
/// rows on run1164's packet (`tools/recomp/stat_keys.py`), live and decided.
/// From hidden, F12 shows page 0 and shift F12 page 8, whatever the page.
#[test]
fn f12_steps_the_score_list_s_page() {
    let Some(mut d) = stood(&RUN1164) else {
        return;
    };
    let (map, options) =
        play::keys::default_tables(&install().expect("the install")).expect("the tables");
    assert_eq!((map[119], options[119]), ((0x7b, -1), (123, -1)));
    assert_eq!((map[120], options[120]), ((0x1_007b, -1), (124, -1)));
    // `(shift, hidden, page)`, and the page and whether hidden after.
    let theirs = [
        ((false, false, 0), (1, false)),
        ((false, false, 1), (2, false)),
        ((false, false, 8), (0, true)),
        ((false, true, 0), (0, false)),
        ((false, true, 1), (0, false)),
        ((false, true, 8), (0, false)),
        ((true, false, 0), (8, true)),
        ((true, false, 1), (0, false)),
        ((true, false, 8), (7, false)),
        ((true, true, 0), (8, false)),
        ((true, true, 1), (8, false)),
        ((true, true, 8), (8, false)),
    ];
    let sounds = |d: &Driver| (d.app.feedback, d.app.pref_changes, d.app.minted.len());
    for decided in [false, true] {
        let sim = d.app.world.runner.sim_mut_for_a_test();
        sim.leaders.victory_checked = decided;
        let ours = theirs.map(|(from, _)| {
            let (shift, hidden, page) = from;
            (d.app.input.stat_mode, d.app.input.stats_hidden) = (page, hidden);
            d.app.input.garrisoning = true;
            let before = sounds(&d);
            d.app.input.mods.shift = shift;
            d.key(Key::Named(NamedKey::F12));
            d.app.input.mods.shift = false;
            let heard = (before.0 + 1, before.1 + 1, before.2);
            let after = (d.app.input.stat_mode, d.app.input.stats_hidden);
            // Every page it steps onto draws (item 5624), and the wrap nothing.
            let f = frame::console_frame(&d.app.world, 0).expect("the frame");
            let laid = frame::score_layers(&f, &d.app.world, &d.app.input, (1920, 1080));
            assert_eq!(laid.iter().any(|l| !l.pos.is_empty()), !after.1, "{from:?}");
            (from, after, sounds(&d) == heard && !d.app.input.garrisoning)
        });
        assert_eq!(ours, theirs.map(|(from, to)| (from, to, true)));
    }
}

/// A recording played to its packet's frame, for the technology page:
/// run1164's line has nothing to order.
static RUN2365: Packet = Packet {
    run: "2365",
    map: "map-18",
    frame: 4957,
    selected: None,
    recording: Some("item5145-row030-24000"),
    strip: 2,
    closed: false,
};

/// The words and the spots of the pages' lines on `p`'s stage against the
/// original's entries on its packet (item 5601, `docs/CLIENT_INPUT.md`
/// §137.4): ours' own game answers for every one.
fn pages_are_the_original_s(p: &Packet, pages: &[u32]) {
    use frame::pages::tests as oracle;
    use frame::score::{Item, Spot};
    let tables =
        oracle::table().and_then(|t| Ok([t, oracle::plain_table()?, oracle::wonders_table()?]));
    let tables = match tables {
        Ok(t) => t.concat(),
        Err(e) => return println!("skipping: {e}"),
    };
    let packets = oracle::packets(&tables);
    let rows = &packets[format!("run{}", p.run).as_str()];
    let Some(mut d) = stood(p) else {
        return;
    };
    let seat = rows
        .iter()
        .find(|r| r[0] == "game")
        .expect("the game's row")[3];
    d.app.input.player = seat.parse().expect("a seat");
    let mut parted = Vec::new();
    for &page in pages {
        d.app.input.stat_mode = page;
        let laid = frame::score_lines(&d.app.world, d.app.input.player, page, (1920, 1080));
        let ours: Vec<(i32, String)> = laid
            .iter()
            .rev()
            .map(|l| {
                let of = match l.spot {
                    Some((Spot::Leader(who), _)) => who as i32,
                    Some((Spot::Group(slot), _)) => slot.into(),
                    Some((Spot::Upgrades(Some(t)), _)) => t as i32 + rondata::load::BASE_BUILDTYPES,
                    _ => -1,
                };
                let words = l.items.iter().find_map(|i| match i {
                    Item::Text(_, _, s) => Some(s.clone()),
                    _ => None,
                });
                (of, words.expect("a line's words"))
            })
            .collect();
        let theirs: Vec<(i32, String)> = oracle::entries(rows, page)
            .into_iter()
            // Page 8's empty lines have no height (§137.7).
            .filter(|e| !e.3.is_empty())
            // A plain line's `who` is the seat; it has no spot.
            .map(|(_, who, _, words)| {
                (
                    if PLAIN.contains(&page) { -1 } else { who },
                    words.to_string(),
                )
            })
            .collect();
        println!("run{} page {page}: {ours:?}", p.run);
        if ours != theirs {
            parted.push((page, ours, theirs));
        }
        let f = frame::console_frame(&d.app.world, d.app.input.player).expect("the frame");
        let layers = frame::score_layers(&f, &d.app.world, &d.app.input, (1920, 1080));
        assert!(layers.iter().any(|l| !l.pos.is_empty()), "drawn");
    }
    assert!(
        parted.is_empty(),
        "run{}, ours and theirs: {parted:#?}",
        p.run
    );
    technology_of_every_seat(p, &d);
}

/// The technology page of every leader of the four stages, the console
/// seated on it: `tools/recomp/stat_pages.py --seats --pages 5` on the four
/// packets, the heading left out (item 5620, `docs/CLIENT_INPUT.md` §137.4).
/// Two hold a Senate and no government: its line counts the two to pick.
const SEATS: [(&str, &[&[&str]]); 4] = [
    (
        "1164",
        &[
            &[],
            &[
                "Library (1)",
                "University (1)",
                "Granary (1)",
                "Redoubt (1)",
            ],
        ],
    ),
    (
        "1575",
        &[
            &["Library (4)"],
            &["Library (1)", "Senate (2)"],
            &["Library (1)", "Senate (2)"],
        ],
    ),
    ("1936", &[&["Library (4)"], &["Library (5)"]]),
    (
        "2365",
        &[
            &["Library (3)", "University (1)"],
            &[],
            &[],
            &["Library (2)", "Granary (1)", "Smelter (1)", "Fortress (1)"],
            &["Library (2)", "Lumber Mill (2)", "Fortress (2)"],
            &["Library (1)"],
            &["Library (1)", "Smelter (1)", "Fortress (2)"],
            &["Library (1)", "Fortress (2)"],
        ],
    ),
];

/// [`SEATS`]' rows of `p` against ours' own game's.
fn technology_of_every_seat(p: &Packet, d: &Driver) {
    let (_, theirs) = SEATS.iter().find(|r| r.0 == p.run).expect("its rows");
    let ours: Vec<Vec<String>> = (0..theirs.len())
        .map(|who| {
            let laid =
                frame::score_lines(&d.app.world, who as sim::Player, TECHNOLOGY, (1920, 1080));
            let words = laid.iter().rev().flat_map(|l| &l.items);
            words
                .filter_map(|i| match i {
                    frame::score::Item::Text(_, _, s) => Some(s.clone()),
                    _ => None,
                })
                .skip(1)
                .collect()
        })
        .collect();
    println!("run{} technology, a seat a row: {ours:?}", p.run);
    assert_eq!(ours, *theirs, "run{}", p.run);
}

use frame::group_page::GROUPS;
use frame::pages::{DIPLOMACY, ECONOMY, LIBRARY, MARKET, TECHNOLOGY, WONDERS};
const PAGES: [u32; 7] = [
    LIBRARY, MARKET, ECONOMY, TECHNOLOGY, GROUPS, WONDERS, DIPLOMACY,
];
/// Items 5602's and 5624's (§137.6, §137.7), which lay no spot.
const PLAIN: [u32; 4] = [LIBRARY, MARKET, ECONOMY, WONDERS];

#[test]
fn the_score_list_s_pages_on_run1164() {
    pages_are_the_original_s(&RUN1164, &PAGES);
}

/// The stage has none of the run's own orders, one of which made the seat
/// and leader 1 meet, so its diplomacy page is not asked.
#[test]
fn the_technology_page_on_run1575() {
    pages_are_the_original_s(&RUN1575, &PAGES[..6]);
}

/// Farmers, lumberjacks with room left, and a market of two goods.
#[test]
fn the_plain_pages_on_run1936() {
    pages_are_the_original_s(&RUN1936, &PLAIN);
}

/// Eight leaders in four teams, a Library and a University.
#[test]
fn the_score_list_s_pages_on_run2365() {
    pages_are_the_original_s(&RUN2365, &PAGES);
}

/// **An unmet leader is `Computer` only where its nation was rolled**
/// (`leader_flags & 0x10`), on page 0 and on the diplomacy page. Ours hid
/// every unmet computer's until item 5601. **A person is always named**
/// (`leader_flags & 4`, item 5620): the original's own pages on run1164's
/// packet, the two bits and the meeting poked, eight cases.
#[test]
fn an_unmet_leader_s_name_is_kept_back_only_when_its_nation_was_rolled() {
    let Some(mut d) = stood(&RUN1164) else {
        return;
    };
    for (rolled, met, person, name) in [
        (false, false, false, "Abraham Lincoln"),
        (true, true, false, "Abraham Lincoln"),
        (true, false, false, "Computer"),
        (true, false, true, rondata::lobby::PERSON),
        (false, false, true, rondata::lobby::PERSON),
    ] {
        let sim = d.app.world.runner.sim_mut_for_a_test();
        sim.cities.nation[1].human = person;
        let leaders = &mut sim.leaders;
        leaders.random_tribe = vec![false, rolled];
        let word = &mut leaders.treaties[0][1];
        *word = *word & !1 | i32::from(met);
        for page in [frame::score::DEFAULT_MODE, frame::pages::DIPLOMACY] {
            let laid = frame::score_lines(&d.app.world, 0, page, (1920, 1080));
            let of = Some(frame::score::Spot::Leader(1));
            let line = laid.iter().find(|l| l.spot.map(|s| s.0) == of);
            let named = line
                .expect("its line")
                .items
                .iter()
                .any(|i| matches!(i, frame::score::Item::Text(_, _, s) if s.starts_with(name)));
            assert!(
                named,
                "rolled {rolled}, met {met}, person {person}, page {page}: {line:?}"
            );
        }
    }
}

/// **A left click on a line of the technology page selects a building of
/// its type** (item 5601, `on_spot_left_click@007f0cb0`'s kind 2, option
/// 101), and on the heading's nothing: its spot is of −1.
#[test]
fn a_click_on_a_technology_line_cycles_its_buildings() {
    let Some(mut d) = stood(&RUN1575) else {
        return;
    };
    d.app.input.stat_mode = frame::pages::TECHNOLOGY;
    let spots = frame::score_spots(&d.app.world, &d.app.input, (1920, 1080));
    let [(library, line), (heading, top)] = spots[..] else {
        panic!("the Library's line and the heading: {spots:?}");
    };
    assert_eq!(heading, frame::score::Spot::Upgrades(None));
    let frame::score::Spot::Upgrades(Some(ty)) = library else {
        panic!("{library:?}");
    };
    let mut click = |r: hud::Rect| {
        d.move_to(r.x + r.w / 2, r.y + r.h / 2);
        d.press(MouseButton::Left);
        d.release(MouseButton::Left);
        d.app.input.selection.clone()
    };
    assert_eq!(click(top), []);
    let took = click(line);
    let scene = d.app.world.runner.scene(Some(0));
    let of = |id| {
        scene
            .buildings
            .iter()
            .find(|b| b.id == id)
            .expect("a building")
    };
    assert_eq!(
        took.iter().map(|&id| of(id).ty).collect::<Vec<_>>(),
        [Some(ty)]
    );
    assert!(d.app.input.building);
}

/// `blip_pages.py`'s rows of a run, or what is missing.
fn blip_rows(run: &str) -> Result<Vec<String>, String> {
    let home = std::env::var_os("HOME").unwrap_or_default();
    let path = std::path::Path::new(&home).join("ron-data/blip-pages/pages.tsv");
    let text = std::fs::read_to_string(&path).map_err(|e| {
        let tool = "tools/recomp/blip_pages.py";
        format!("{}: {e}; `{tool}` writes it", path.display())
    })?;
    let run = format!("run{run}\t");
    let rows: Vec<String> = text
        .lines()
        .filter_map(|l| l.strip_prefix(run.as_str()).map(str::to_string))
        .collect();
    assert!(!rows.is_empty(), "no row of {run}");
    Ok(rows)
}

/// **The minimap under each page of the score list** (item 5589, §137.2):
/// the blips the original lays on a packet under `stat_mode` 0 to 8, by its
/// fog and by the reveal, on both halves of the blink, are ours, and so is
/// what its borders are asked for with the list shown and hidden.
fn the_minimap_of(p: &'static Packet) {
    let rows = match blip_rows(p.run) {
        Ok(r) => r,
        Err(e) => return println!("skipping: {e}"),
    };
    let Some(mut d) = stood(p) else {
        return;
    };
    let rows: Vec<Vec<&str>> = rows.iter().map(|r| r.split('\t').collect()).collect();
    let key = |q: &minimap::blips::Quad| {
        let near = |v: f32| (v * 50.0).round() as i64;
        (
            q.xy.map(|(x, y)| (near(x), near(y))),
            q.colour,
            format!("{:?}", q.uv),
        )
    };
    let mut parting = Vec::new();
    let mut laid = 0;
    for (page, reveal, phase) in (0..9).flat_map(|p| {
        [(false, false), (false, true), (true, false), (true, true)].map(|(r, h)| (p, r, h))
    }) {
        let case = [page, u32::from(reveal), u32::from(phase)].map(|v| v.to_string());
        let of: Vec<Vec<&str>> = rows
            .iter()
            .filter(|r| r[0] != "borders" && r[..3] == case.each_ref().map(String::as_str))
            .map(|r| r[3..].to_vec())
            .collect();
        d.app.world.fog = (!reveal).then_some(0);
        let world = &d.app.world;
        let theirs = minimap::blips::tests::theirs(world, &of);
        let sel = &d.app.input.selection;
        let ours = minimap::blips::build(world, sel, minimap::QUAD_FRAME, phase, page);
        // Layer 4, the goods a selected gatherer has not taken, is no
        // page's and is not built (parked 5589a).
        for (l, (a, b)) in ours.iter().zip(&theirs).enumerate().take(4) {
            laid += b.len();
            let mut left: Vec<_> = b.iter().map(key).collect();
            let mut extra = Vec::new();
            for q in a.iter().map(key) {
                match left.iter().position(|t| *t == q) {
                    Some(i) => drop(left.swap_remove(i)),
                    None => extra.push(q),
                }
            }
            if !(left.is_empty() && extra.is_empty()) {
                parting.push(format!(
                    "page {page} reveal {reveal} phase {phase} layer {l}: {} theirs alone {:?}, {} ours alone {:?}",
                    left.len(), left.first(), extra.len(), extra.first(),
                ));
            }
        }
    }
    println!("run{}: {laid} quads, {} parting", p.run, parting.len());
    assert!(parting.is_empty(), "run{}:\n{}", p.run, parting.join("\n"));
    // The borders: the inside of a territory is under the reference alpha.
    for page in 0..9 {
        for hidden in [false, true] {
            let (page_s, shown) = (page.to_string(), if hidden { "0" } else { "1" });
            let asked = rows
                .iter()
                .find(|r| r[..3] == ["borders", page_s.as_str(), shown])
                .expect("a row");
            let stats = minimap::Stats { page, hidden };
            let land = minimap::land(&d.app.world, minimap::QUAD_FRAME, stats);
            let edge = minimap::WHO_ALPHA_REF as u8;
            let whole = land.iter().any(|l| l.alpha < edge);
            assert_eq!(whole, asked[3] == "1", "{stats:?}");
            assert!(land.iter().any(|l| l.alpha > edge), "the edge, always");
        }
    }
}

/// **A worked oil is its owner's neon on the minimap** at every page but the
/// military one (item 5589, §137.2), under the fog and under the reveal: the
/// original's rows on run2272's packet and six more, which no stage of ours
/// plays, so a well is laid here. Its site is an oil still, and so is a
/// finished well of another's the seat does not see, the reveal on or off.
#[test]
fn a_worked_oil_is_its_owner_s_neon() {
    let Some(mut d) = stood(&RUN1164) else {
        return;
    };
    const WELL: usize = 0x1a5 - 0x19e;
    let sim = d.app.world.runner.sim_mut_for_a_test();
    let goods = sim.observe_goods();
    let mut oils = goods
        .iter()
        .enumerate()
        .filter(|(_, g)| g.alive && g.ty == 5);
    let far = oils
        .find(|&(i, _)| !sim.good_is_seen(i, 0))
        .expect("unseen")
        .1
        .pos;
    let own = oils.next().expect("another oil").1.pos;
    let mut setup = sim.setup();
    let theirs = setup.init_build(1, WELL, far, false);
    setup.activate(theirs, false, true);
    let well = setup.init_build(0, WELL, own, false);
    for finished in [false, true] {
        if finished {
            let sim = d.app.world.runner.sim_mut_for_a_test();
            sim.setup().activate(well, false, true);
        }
        for (reveal, page) in [false, true]
            .into_iter()
            .flat_map(|r| (0..9).map(move |p| (r, p)))
        {
            d.app.world.fog = (!reveal).then_some(0);
            let size = minimap::QUAD_FRAME;
            let quads = minimap::blips::build(&d.app.world, &[], size, false, page);
            let of = |p| {
                let c = minimap::pings::neon(p);
                quads[1].iter().filter(|q| q.colour == c).count()
            };
            let want = (usize::from(finished && page != 1), 0);
            assert_eq!(
                (of(0), of(1)),
                want,
                "finished {finished}, reveal {reveal}, page {page}"
            );
        }
    }
}

#[test]
fn the_minimap_s_pages_on_run1164() {
    the_minimap_of(&RUN1164);
}

#[test]
fn the_minimap_s_pages_on_run1575() {
    the_minimap_of(&RUN1575);
}

#[test]
fn the_minimap_s_pages_on_run1900() {
    the_minimap_of(&RUN1900);
}

#[test]
fn the_minimap_s_pages_on_run1923() {
    the_minimap_of(&RUN1923);
}

/// **`display` and alt I close the bar and open it** (item 5562, §124.6):
/// each is the feedback, the flip, the collapse sound and the common block,
/// and no order; a right click, and a press let go off the button, are
/// nothing. `display` stands in one place either way, and the next game
/// opens as this one was left.
#[test]
fn the_bar_s_button_and_its_key() {
    let Some(mut d) = stood(&RUN1164) else {
        return;
    };
    let (map, options) =
        play::keys::default_tables(&install().expect("the install")).expect("the tables");
    let e = options.iter().position(|o| *o == (317, -1));
    assert_eq!(e, Some(wholekey::BAR.0));
    assert_eq!(map[wholekey::BAR.0], (wholekey::BAR.1, -1));
    assert_eq!(wholekey::action(wholekey::BAR.1), wholekey::Action::Bar);
    assert!(!input::Input::new(0).bar_closed, "a fresh profile's");
    let size = (1920, 1080);
    let (minted, sounds) = (d.app.minted.len(), (d.app.feedback, d.app.collapses));
    let held = d.app.input.selection.clone();
    let r = frame::display_button(&d.app.world, &d.app.input, size).expect("the button");
    let (x, y) = (r.x + r.w / 2, r.y + r.h / 2);
    let city = (700, 990);
    let map_at = |d: &Driver, x| d.app.hit_test((x, 990));
    for (i, by_key) in [false, false, true, true].into_iter().enumerate() {
        let stood = i % 2 == 1;
        assert_eq!(d.app.input.bar_closed, stood);
        assert_eq!(d.app.hit_test((x, y)), MouseWindow::Button(r));
        let (here, there) = if stood { (1742, 485) } else { (485, 1742) };
        assert_eq!(map_at(&d, here), MouseWindow::Minimap, "act {i}");
        assert_ne!(map_at(&d, there), MouseWindow::Minimap, "act {i}");
        // Beside the closed panel's corner the click is the world's.
        assert_eq!(d.app.hit_test(city) == MouseWindow::Console, stood);
        d.app.input.garrisoning = true;
        d.click(MouseButton::Right, x, y);
        d.move_to(x, y);
        d.press(MouseButton::Left);
        d.move_to(900, 500);
        d.release(MouseButton::Left);
        assert_eq!(d.app.input.bar_closed, stood, "act {i}");
        assert!(d.app.input.garrisoning);
        if by_key {
            d.app.input.mods.alt = true;
            d.key(ch("i"));
            d.app.input.mods.alt = false;
        } else {
            d.click(MouseButton::Left, x, y);
        }
        assert!(!d.app.input.garrisoning, "act {i} runs the common block");
        assert_eq!(d.app.input.bar_closed, !stood, "act {i}");
    }
    assert_eq!(d.app.minted.len(), minted, "no order");
    assert_eq!(d.app.input.selection, held);
    let after = (d.app.feedback, d.app.collapses);
    assert_eq!(after, (sounds.0 + 4, sounds.1 + 4));
    d.app.input.bar_closed = true;
    d.app.return_to_lobby();
    d.start();
    assert!(d.app.input.bar_closed, "the next game's");
}

/// The selected city's queue filled with units of these types.
fn queue_of(d: &mut Driver, types: &[usize]) {
    let o = d.app.input.selection[0].o;
    let sim = d.app.world.runner.sim_mut_for_a_test();
    let mut own = sim.buildings.iter();
    let own = own.position(|b| b.owner == 0 && b.index == o && b.alive);
    let at = own.expect("the city");
    let item = |&t| sim::cities::production::Item::queued(t, &Default::default());
    sim.buildings[at].queue.items = types.iter().map(item).collect();
}

/// **A closed bar's map stays the map's with a queue** (items 5596 and
/// 5608, §140; the ledger's A-20): ours' CANCEL box, 180 by 36 at (1732,
/// 992), lay over it, and a click there cancelled the city's slot 0.
#[test]
fn a_closed_bar_s_map_is_clear_of_the_queue() {
    let Some(mut d) = stood(&RUN2883B) else {
        return;
    };
    let over = (1742, 1000);
    assert_eq!(d.app.hit_test(over), MouseWindow::Minimap, "nothing queued");
    queue_of(&mut d, &[0]);
    assert_eq!(d.app.hit_test(over), MouseWindow::Minimap);
    d.click(MouseButton::Left, over.0, over.1);
    let minted = d.app.minted.iter().flat_map(|o| &o.2);
    let cancels = |c: &&_| matches!(c, rondata::commands::Command::Unqueue { .. });
    assert_eq!(minted.filter(cancels).count(), 0);
}

/// **A closed bar's follow stops when the drag leaves the quad** (item
/// 5562, §124.6), and stays stopped back on it; an open bar's goes on, at (900, 300) as on run1164's
/// packet. The point under a pixel is the open minimap's under the same
/// pixel of its own window.
#[test]
fn a_closed_bar_s_follow_ends_off_the_quad() {
    let Some(mut d) = stood(&RUN1164) else {
        return;
    };
    for closed in [false, true] {
        d.app.input.bar_closed = closed;
        let dx = if closed { 1258 } else { 0 };
        d.move_to(485 + dx, 990);
        d.press(MouseButton::Left);
        assert!(d.app.minimap_held);
        let look = |d: &Driver| (d.app.camera.loc_x, d.app.camera.loc_y);
        d.app.input.bar_closed = false;
        let want = d.app.minimap_at((500, 1000)).expect("on the map");
        d.app.input.bar_closed = closed;
        d.move_to(500 + dx, 1000);
        assert_eq!(look(&d), (want.0 as f32, want.1 as f32), "closed {closed}");
        d.move_to(900, 300);
        assert_eq!(d.app.minimap_held, !closed);
        let left = look(&d);
        assert_eq!(left == (want.0 as f32, want.1 as f32), closed);
        d.move_to(470 + dx, 980);
        assert_eq!(look(&d) == left, closed, "back on the quad");
        d.release(MouseButton::Left);
        // The closed one's release found no follow, and dropped nothing.
        assert_eq!(d.app.mouse_capture.is_some(), closed);
        d.click(MouseButton::Right, 900, 300);
        assert_eq!(d.app.mouse_capture, None);
    }
}

/// **Who holds the mouse after a follow let go off the quad** (item 5562,
/// §124.6): `tools/recomp/closed_follow.py`'s seven chains, on run1164's
/// packet with the bar open and run2883's with it closed. After each event,
/// the holder (`m` the minimap, `c` the console, `-` none) and `moving_cam`.
/// Closed, the minimap keeps the mouse until a left release finds the
/// follow standing, or a right one comes.
#[test]
fn a_closed_bar_s_follow_let_go_off_the_quad() {
    let Some(mut d) = stood(&RUN2883) else {
        return;
    };
    // An event: `L`, `l`, `R`, `r` the presses and releases, `H` a move;
    // 1 at the map's point and 0 off it, at (900, 300).
    let chains: [(&str, [&str; 2]); 7] = [
        ("L1 H1 l1", ["m1 m1 -0", "m1 m1 -0"]),
        ("L1 H0 H1 l1", ["m1 m1 m1 -0", "m1 m0 m0 m0"]),
        ("L1 H0 l0", ["m1 m1 -0", "m1 m0 m0"]),
        ("L1 H0 l0 L0 l0", ["m1 m1 -0 c0 -0", "m1 m0 m0 m1 m0"]),
        ("L1 H0 l0 L1 l1", ["m1 m1 -0 m1 -0", "m1 m0 m0 m1 -0"]),
        ("L1 H0 l0 R0 r0", ["m1 m1 -0 c0 -0", "m1 m0 m0 m0 -0"]),
        ("L1 l0 L0 l1", ["m1 -0 c0 -0", "m1 m0 m1 -0"]),
    ];
    for (events, theirs) in chains {
        for (closed, theirs) in [false, true].into_iter().zip(theirs) {
            d.app.input.bar_closed = closed;
            (d.app.mouse_capture, d.app.internal_capture) = (None, None);
            d.app.minimap_held = false;
            let on = (if closed { 1742 } else { 485 }, 990);
            let mut ours = Vec::new();
            for e in events.split(' ') {
                let (x, y) = if e.ends_with('1') { on } else { (900, 300) };
                // The packet's chain runs no move between two events; ours'
                // cursor is put there by the event itself.
                d.app.cursor = (x, y);
                match &e[..1] {
                    "L" => d.press(MouseButton::Left),
                    "l" => d.release(MouseButton::Left),
                    "R" => d.press(MouseButton::Right),
                    "r" => d.release(MouseButton::Right),
                    _ => d.move_to(x, y),
                }
                let holder = match d.app.mouse_capture {
                    Some(MouseWindow::Minimap) => "m",
                    Some(MouseWindow::Console) => "c",
                    None => "-",
                    w => panic!("{w:?}"),
                };
                ours.push(format!("{holder}{}", u8::from(d.app.minimap_held)));
            }
            assert_eq!(ours.join(" "), theirs, "{events}, closed {closed}");
        }
    }
}

/// **The closed minimap is drawn where it is hit** (item 5562): every point
/// of its background stands on the moved quad, and nothing is composed over
/// it. No pixel is compared with the original's.
#[test]
fn a_closed_bar_draws_its_minimap_where_it_is_hit() {
    let Some(mut d) = stood(&RUN2883) else {
        return;
    };
    let side = minimap::BACK as usize;
    d.app.world.minimap.as_mut().expect("the map").rgba = vec![0; side * side * 4];
    let size = (1920u32, 1080u32);
    let camera = d.app.camera;
    // The first layer is the map's background, two triangles or more.
    let spans = [false, true].map(|closed| {
        d.app.input.bar_closed = closed;
        let input = d.app.input.clone();
        let built = crate::build(&mut d.app.world, &camera, size, 0.0, Some(&input));
        let px = |x: f32| ((x + 1.0) / 2.0 * 1920.0).round() as i32;
        let xs = built.screen_points();
        let least = xs.iter().map(|p| px(p[0])).min().expect("points");
        let most = xs.iter().map(|p| px(p[0])).max().expect("points");
        (least, most)
    });
    assert_eq!(spans[1].0 - spans[0].0, 1258);
    assert_eq!(spans[1].1 - spans[0].1, 1258);
}

/// **The mini library's toggle stands under the pointer and the press**
/// (item 5686): on run1164's packet, bar open and closed, the window's own
/// layers draw one picture there up, hovered, down and let go, and every
/// pixel of it is the button's to the mouse. Its press opens nothing.
#[test]
fn the_mini_library_s_toggle_draws_the_same_under_a_press() {
    let Some(mut d) = stood(&RUN1164) else {
        return;
    };
    let toggle = hud::Rect {
        x: 911,
        y: 25,
        w: 99,
        h: 11,
    };
    let side = minimap::BACK as usize;
    d.app.world.minimap.as_mut().expect("the map").rgba = vec![0; side * side * 4];
    let camera = d.app.camera;
    let draw = |d: &mut Driver| {
        let input = d.app.input.clone();
        let built = crate::build(&mut d.app.world, &camera, (1920, 1080), 0.0, Some(&input));
        frame::tests::drawn_part(built.screen_layers(), (1920, 1080), toggle)
    };
    for closed in [false, true] {
        d.app.input.bar_closed = closed;
        d.move_to(900, 300);
        let up = draw(&mut d);
        assert!(up.iter().all(Option::is_some), "closed {closed}: a hole");
        let minted = d.app.minted.len();
        d.move_to(960, 30);
        assert_eq!(draw(&mut d), up, "closed {closed}: hovered");
        d.press(MouseButton::Left);
        assert_eq!(draw(&mut d), up, "closed {closed}: down");
        d.release(MouseButton::Left);
        assert_eq!(draw(&mut d), up, "closed {closed}: let go");
        assert_eq!(d.app.minted.len(), minted, "closed {closed}: an order");
        for (x, y) in [(911, 25), (1009, 25), (911, 35), (1009, 35)] {
            assert_eq!(d.app.hit_test((x, y)), MouseWindow::Button(toggle));
        }
    }
}

/// **The picture is where the mouse finds it** (item 5560): under each word,
/// what the box draws stands inside the strip's three windows and reaches
/// their right side, and every button that shows is drawn. Closed, the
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
            assert!(drawn(middle.0, middle.1), "flags {flags}: {area:?}");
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
        // What each writes, and that it is drawn as it is pressed (item 5595).
        let figures = frame::cap_figures(&d.app.world, who as u8, 3).expect("the figures");
        for (good, buy, _, lit) in trades(&d) {
            let (ask, bid) = offer[[0, 1, 4].iter().position(|&g| g == good).unwrap()].unwrap();
            let price = if buy { ask } else { bid };
            assert_eq!(
                figures.goods.trade(good, buy),
                (Some(price), lit),
                "{stock:?}"
            );
        }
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

/// **The open market's rectangle on run2924's photograph** (item 5595,
/// §139), run2881's state: `[pixels, within two levels]`. The 28 that part
/// are the headings' glyph edges, 3 to 8 levels off, in register.
const RUN2924_MARKET: [usize; 2] = [12_720, 12_692];

/// **The open infrastructure's rectangle on run2925's photograph** (item
/// 5598, §139.1), run2882's state: `[pixels, within two levels]`.
const RUN2925_INFRA: [usize; 2] = [10_375, 10_375];

/// **The infrastructure's `(count, most)` by `TypeIndex`** (food, timber,
/// wealth, knowledge, metal, oil), a leader of a packet a row:
/// `tools/recomp/infra_count.py`, `draw_infra_area@00818270` run on each.
/// run2882's is run2925's packet.
type Gathered = (&'static str, u8, [(i32, i32); 6]);
const GATHERERS: [Gathered; 19] = [
    ("2882", 0, [(0, 0), (4, 4), (0, 0), (0, 0), (0, 0), (0, 0)]),
    ("2882", 1, [(5, 8), (3, 8), (3, 5), (1, 7), (3, 6), (0, 3)]),
    ("1164", 0, [(0, 0), (4, 4), (0, 0), (0, 0), (0, 0), (0, 0)]),
    ("1164", 1, [(5, 8), (3, 8), (3, 5), (1, 7), (3, 6), (0, 3)]),
    ("1575", 0, [(3, 3), (4, 4), (0, 0), (0, 0), (0, 0), (0, 0)]),
    ("1575", 1, [(4, 4), (3, 5), (0, 0), (0, 7), (0, 0), (1, 1)]),
    ("1575", 2, [(1, 4), (3, 4), (0, 1), (0, 7), (0, 6), (2, 2)]),
    ("1936", 0, [(3, 3), (2, 7), (0, 0), (0, 0), (0, 0), (0, 0)]),
    ("1936", 1, [(7, 7), (7, 12), (0, 1), (0, 0), (0, 0), (0, 0)]),
    ("1900", 0, [(3, 3), (7, 7), (0, 0), (0, 0), (0, 0), (0, 0)]),
    ("1900", 1, [(1, 5), (1, 9), (3, 3), (0, 7), (0, 6), (0, 0)]),
    ("1923", 0, [(3, 3), (2, 7), (0, 0), (0, 0), (0, 0), (0, 0)]),
    ("1923", 1, [(7, 7), (7, 12), (0, 1), (0, 0), (0, 0), (0, 0)]),
    ("1165", 0, [(3, 3), (6, 6), (0, 0), (0, 0), (0, 0), (0, 0)]),
    ("1165", 1, [(4, 8), (6, 10), (3, 3), (0, 7), (0, 5), (3, 4)]),
    ("1166", 0, [(1, 1), (6, 6), (0, 0), (0, 0), (0, 0), (0, 0)]),
    ("1166", 1, [(5, 8), (6, 10), (3, 4), (0, 7), (3, 5), (3, 4)]),
    ("1416", 0, [(0, 0), (6, 6), (0, 0), (0, 0), (0, 0), (0, 0)]),
    ("1416", 1, [(6, 8), (5, 12), (3, 4), (0, 7), (1, 8), (3, 5)]),
];

/// Packets with Citizens on a platform, three each (item 5598): counted, never
/// pressed on, so the strip and the selection are the harness's own.
const fn on_platforms(run: &'static str, frame: i64) -> Packet {
    Packet {
        run,
        map: "map-18",
        frame,
        selected: None,
        recording: None,
        strip: 2,
        closed: false,
    }
}

/// **Every leader's six figures on `p`'s packet are the original's** (item
/// 5598, §139.1), the driver left standing.
fn counted(p: &Packet) -> Option<Driver> {
    let d = stood(p)?;
    let sim = d.app.world.runner.sim();
    let rows: Vec<_> = GATHERERS.iter().filter(|r| r.0 == p.run).collect();
    assert!(rows.len() > 1, "run{}", p.run);
    for (run, who, theirs) in rows {
        let ours = sim.gatherers(*who);
        println!("run{run} {who} ours {ours:?} theirs {theirs:?}");
        assert_eq!(ours, *theirs, "run{run} {who}");
    }
    Some(d)
}

/// The counts, then the picture against the original's.
#[test]
fn the_open_infrastructure_is_counted_and_drawn() {
    let Some(d) = counted(&RUN2882) else {
        return;
    };
    let art = frame::console_frame(&d.app.world, 0).expect("the art");
    let strip = &art.caps.as_ref().expect("the strip's art").resources;
    let figures = frame::cap_figures(&d.app.world, 0, 6).expect("the figures");
    let rect = strip.rects_of(&figures.goods, 6).infra;
    println!("the infrastructure's rectangle {rect:?}");
    if let Some(row) = against_photograph(&d, 6, "run2925-4528", rect) {
        println!("RUN2925_INFRA: {row:?}");
        assert_eq!(row, RUN2925_INFRA);
    }
}

#[test]
fn the_gatherers_under_a_city() {
    counted(&RUN1164);
}

#[test]
fn the_gatherers_with_nobody_selected() {
    counted(&RUN1575);
}

#[test]
fn the_gatherers_under_a_citizen() {
    counted(&RUN1936);
}

#[test]
fn the_gatherers_under_a_market() {
    counted(&RUN1900);
}

#[test]
fn the_gatherers_on_russian_platforms() {
    counted(&on_platforms("1165", 3719));
}

#[test]
fn the_gatherers_on_russian_platforms_later() {
    counted(&on_platforms("1166", 3920));
}

#[test]
fn the_gatherers_on_spanish_platforms() {
    counted(&on_platforms("1416", 4016));
}

#[test]
fn the_gatherers_under_a_farm() {
    counted(&RUN1923);
}

/// `[pixels, within two levels]` of `flags`' strip over `rect`, against the
/// photograph `name`.
fn against_photograph(d: &Driver, flags: u32, name: &str, rect: Corners) -> Option<[usize; 2]> {
    let who = d.app.input.player;
    let photo = frame::tests::photo_named("2026-12-23-item-5595", name)?;
    let art = frame::console_frame(&d.app.world, who).expect("the art");
    let figures = frame::cap_figures(&d.app.world, who, flags);
    let (t, at) = art.resource_box(figures).expect("it composes");
    let (n, near) = frame::tests::within_two(&photo, &t, at, &[rect]);
    if std::env::var_os("RON_RES_APART").is_some() {
        for y in rect.1..rect.3 {
            for x in rect.0..rect.2 {
                let o = frame::texel_of(&t, at, x, y).expect("in the box");
                let i = (y as usize * photo.width + x as usize) * 4;
                let p = &photo.rgba[i..i + 3];
                if (0..3).any(|k| o[k].abs_diff(p[k]) > 2) {
                    println!("apart ({x}, {y}) ours {o:?} theirs {p:?}");
                }
            }
        }
    }
    Some([n, near])
}

/// **A dark one is a button and does nothing** (item 5561, §135): run2881's
/// leader has no Market, and `update_visibility` leaves all eight disabled.
/// The press is the button's, never the world's.
#[test]
fn the_open_market_without_a_market_is_dark() {
    let Some(mut d) = stood(&RUN2881) else {
        return;
    };
    // The picture, against the original's (item 5595).
    if let Some(row) = against_photograph(&d, 3, "run2924-4528", (0, 0, 120, 106)) {
        println!("RUN2924_MARKET: {row:?}");
        assert_eq!(row, RUN2924_MARKET);
    }
    faces_equal("2924", &d, d.app.world.runner.sim(), 0);
    column_photographed(&d);
    disband_pictured(&d);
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
    assert_eq!(LAYOUTS.map(|p| p.1), [both; 5]);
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
        closed: false,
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
    // A leader's sites too, in its list's order (item 5624, §137.7).
    let who = |v: &[Laid]| v.iter().map(|l| l.1).collect::<Vec<_>>();
    assert_eq!(who(&theirs), who(&ours), "run{}: who is in it", run);
    let at = |v: &[Laid]| v.iter().map(|l| l.0).collect::<Vec<_>>();
    assert_eq!(at(&theirs), at(&ours), "run{}: where", run);
    faces_equal(run, d, game, seat);
}

/// **A button as the original draws it** (item 5617, §141): whose, the
/// building, the picture's page and corner on it, `percent_done`'s two
/// operands on the packet (`None` for the four whose operands the reader's
/// table does not print) and its bar's width.
type Drawn = (
    u8,
    i16,
    (&'static str, usize, usize),
    Option<(i32, i32)>,
    i32,
);

#[test]
fn a_click_on_the_column_selects_a_rival_s_site() {
    if let Some(d) = stood(&RUN2881) {
        column_clicked(d);
    }
}

#[test]
fn a_click_on_the_column_in_a_group_pans_to_its_first() {
    if let Some(d) = stood(&RUN2881) {
        column_clicked_in_a_group(d);
    }
}

/// `IFaceButton::on_redraw@007fc730` run on the packets' own buttons.
const DRAWN: [(&str, &[Drawn]); 7] = [
    (
        "870",
        &[(0, 2007, ("TEX_UNITS_0", 310, 360), Some((5700, 36000)), 8)],
    ),
    (
        "1823",
        &[(
            3,
            2005,
            ("TEX_LIBRARY_3", 124, 160),
            Some((21200, 23450)),
            47,
        )],
    ),
    (
        "1827",
        &[(
            3,
            2047,
            ("TEX_LIBRARY_2", 310, 160),
            Some((12900, 18090)),
            37,
        )],
    ),
    (
        "1844",
        &[(3, 2005, ("TEX_LIBRARY_3", 124, 0), Some((29600, 42210)), 37)],
    ),
    (
        "2268",
        &[
            (
                0,
                2005,
                ("TEX_LIBRARY_3", 434, 40),
                Some((254200, 400000)),
                33,
            ),
            (
                1,
                2033,
                ("TEX_BUILDINGS_3", 186, 0),
                Some((401034, 490000)),
                43,
            ),
            (
                1,
                2034,
                ("TEX_BUILDINGS_3", 186, 40),
                Some((317325, 490000)),
                34,
            ),
            (
                1,
                2037,
                ("TEX_BUILDINGS_3", 124, 120),
                Some((299397, 840000)),
                18,
            ),
            (
                2,
                2033,
                ("TEX_BUILDINGS_3", 62, 80),
                Some((385163, 560000)),
                36,
            ),
            (
                2,
                2034,
                ("TEX_BUILDINGS_3", 0, 80),
                Some((424682, 560000)),
                40,
            ),
            (
                3,
                2041,
                ("TEX_BUILDINGS_3", 124, 40),
                Some((273042, 420000)),
                34,
            ),
            (
                3,
                2036,
                ("TEX_BUILDINGS_3", 0, 80),
                Some((209710, 560000)),
                19,
            ),
            (
                3,
                2037,
                ("TEX_BUILDINGS_3", 62, 80),
                Some((460210, 560000)),
                43,
            ),
            (
                4,
                2033,
                ("TEX_BUILDINGS_3", 62, 80),
                Some((410686, 560000)),
                38,
            ),
            (
                4,
                2041,
                ("TEX_BUILDINGS_3", 186, 40),
                Some((249653, 490000)),
                26,
            ),
            (
                4,
                2037,
                ("TEX_BUILDINGS_3", 0, 80),
                Some((268711, 560000)),
                25,
            ),
            (5, 2052, ("TEX_BUILDINGS_3", 0, 120), None, 9),
            (
                5,
                2045,
                ("TEX_BUILDINGS_3", 124, 80),
                Some((339870, 840000)),
                21,
            ),
            (
                5,
                2047,
                ("TEX_BUILDINGS_3", 124, 120),
                Some((315267, 840000)),
                19,
            ),
            (5, 2049, ("TEX_BUILDINGS_3", 124, 40), None, 15),
            (5, 2050, ("TEX_BUILDINGS_3", 124, 0), None, 28),
            (
                6,
                2035,
                ("TEX_BUILDINGS_3", 124, 40),
                Some((342488, 420000)),
                43,
            ),
            (
                6,
                2036,
                ("TEX_BUILDINGS_3", 124, 0),
                Some((310538, 420000)),
                39,
            ),
            (
                6,
                2038,
                ("TEX_BUILDINGS_3", 124, 120),
                Some((245735, 840000)),
                15,
            ),
            (
                6,
                2040,
                ("TEX_BUILDINGS_3", 62, 40),
                Some((99177, 350000)),
                14,
            ),
            (
                6,
                2043,
                ("TEX_BUILDINGS_3", 62, 120),
                Some((50450, 700000)),
                3,
            ),
            (
                7,
                2031,
                ("TEX_BUILDINGS_3", 62, 80),
                Some((383855, 509090)),
                39,
            ),
            (
                7,
                2032,
                ("TEX_BUILDINGS_3", 0, 80),
                Some((377871, 509090)),
                39,
            ),
            (
                7,
                2034,
                ("TEX_BUILDINGS_3", 186, 0),
                Some((126850, 445454)),
                15,
            ),
            (7, 2035, ("TEX_BUILDINGS_3", 186, 40), None, 30),
            (
                7,
                2037,
                ("TEX_BUILDINGS_3", 62, 40),
                Some((219650, 318181)),
                36,
            ),
            (
                1,
                2005,
                ("TEX_LIBRARY_3", 434, 40),
                Some((314800, 400000)),
                41,
            ),
            (
                2,
                2005,
                ("TEX_LIBRARY_3", 434, 40),
                Some((314800, 400000)),
                41,
            ),
            (
                3,
                2005,
                ("TEX_LIBRARY_3", 434, 40),
                Some((314800, 400000)),
                41,
            ),
            (
                4,
                2005,
                ("TEX_LIBRARY_3", 434, 40),
                Some((314800, 400000)),
                41,
            ),
            (
                5,
                2005,
                ("TEX_LIBRARY_3", 434, 40),
                Some((314800, 400000)),
                41,
            ),
            (
                6,
                2005,
                ("TEX_LIBRARY_3", 434, 40),
                Some((314800, 400000)),
                41,
            ),
            (
                7,
                2005,
                ("TEX_LIBRARY_3", 434, 40),
                Some((314800, 400000)),
                41,
            ),
        ],
    ),
    (
        "2924",
        &[
            (
                1,
                2033,
                ("TEX_BUILDINGS_3", 124, 0),
                Some((536022, 600000)),
                47,
            ),
            (
                1,
                2039,
                ("TEX_BUILDINGS_3", 0, 40),
                Some((373244, 400000)),
                49,
            ),
        ],
    ),
    (
        "1857b",
        &[
            (
                3,
                2005,
                ("TEX_LIBRARY_3", 248, 40),
                Some((11000, 33500)),
                17,
            ),
            (
                2,
                2053,
                ("TEX_BUILDINGS_3", 62, 0),
                Some((109307, 400000)),
                14,
            ),
        ],
    ),
];

/// **The column on run2924's photograph**, two sites of a rival's wonders
/// (item 5617): `[pixels, within two levels]` over each button and its
/// outline.
const RUN2924_COLUMN: [[usize; 2]; 2] = [[65 * 43, 65 * 43]; 2];

/// **A click on the column selects and centres** (item 5617, §141;
/// `on_button_clicked@008113a0` run on run2924's packet from the message
/// handler): a rival's wonder selected, the pan started, the sound, and no
/// order; a second click pans alone. A right click and a press let go off
/// the button do nothing; unseen, the sound alone.
fn column_clicked(mut d: Driver) {
    let laid = |d: &Driver| {
        let (who, prefs) = (d.app.input.player, d.app.input.prefs.prefs);
        frame::column::laid(d.app.world.runner.sim(), who, prefs, 1920)
    };
    let (e, r) = laid(&d)[0];
    assert_eq!((e.who, e.o), (1, 2033));
    let id = sim::observe::ObjId { who: e.who, o: e.o };
    let (x, y) = r.centre();
    let (minted, sounds) = (d.app.minted.len(), d.app.feedback);
    let held = d.app.input.selection.clone();
    assert!(!held.contains(&id));
    assert_eq!(d.app.hit_test((x, y)), MouseWindow::Button(r));
    d.app.input.garrisoning = true;
    d.app.feel.pan_to = None;
    d.click(MouseButton::Right, x, y);
    d.move_to(x, y);
    d.press(MouseButton::Left);
    d.move_to(900, 500);
    d.release(MouseButton::Left);
    let still = |d: &Driver| {
        d.app.input.selection == held && d.app.feel.pan_to.is_none() && d.app.input.garrisoning
    };
    assert!(still(&d) && d.app.feedback == sounds, "neither is a click");

    let sim = d.app.world.runner.sim();
    let b = &sim.buildings[sim.building_by_o(id.who, id.o).expect("the site")];
    // atan(π/3) is 0.8085.
    let up = (f64::from(b.z.min(2000)) / 0.808_448_8) as i32;
    let want = Some((b.pos.x - up, b.pos.y - up));
    println!("the site at {:?} height {} pans to {want:?}", b.pos, b.z);
    for act in 1..3 {
        d.app.feel.pan_to = None;
        d.app.input.garrisoning = true;
        d.click(MouseButton::Left, x, y);
        assert_eq!(d.app.input.selection, [id], "click {act}");
        assert!(d.app.input.building && !d.app.input.garrisoning);
        assert_eq!(d.app.feel.pan_to, want, "click {act}");
        assert_eq!(d.app.feedback, sounds + act);
    }
    // The same site never seen: the sound, and nothing else.
    let sim = d.app.world.runner.sim_mut_for_a_test();
    let at = sim.building_by_o(id.who, id.o).expect("the site");
    (sim.buildings[at].ever_seen, sim.buildings[at].visible) = (0, 0);
    d.app.feel.pan_to = None;
    // A group taken drops what is armed (item 5754): armed after it.
    d.app.input.take(held.clone(), true);
    d.app.input.garrisoning = true;
    d.click(MouseButton::Left, x, y);
    assert!(still(&d) && d.app.feedback == sounds + 3, "unseen");
    assert_eq!(d.app.minted.len(), minted, "no order");
}

/// **A click on one of several selected pans to the selection's first**
/// (item 5643, §145.4; `GroupData::get_loc@0070e030`): two of the seat's
/// buildings at work, both selected, and each one's button.
fn column_clicked_in_a_group(mut d: Driver) {
    let sim = d.app.world.runner.sim_mut_for_a_test();
    let own = |b: &&sim::cities::building::Building| b.alive && b.active && b.owner == 0;
    let two: Vec<i16> = sim.buildings.iter().filter(own).map(|b| b.index).collect();
    let [first, second, ..] = two[..] else {
        panic!("two finished buildings: {two:?}");
    };
    let full = |sim: &sim::Sim| {
        let mut b = sim.buildings.iter();
        b.find(|b| !b.queue.items.is_empty())
            .map(|b| b.queue.clone())
    };
    // A disband at the head is shown whatever the seat has.
    let mut queue = full(sim).expect("a queue");
    queue.items.truncate(1);
    queue.items[0].disband = true;
    for o in [first, second] {
        let at = sim.building_by_o(0, o).expect("it stands");
        sim.buildings[at].queue = queue.clone();
    }
    let ids = [first, second].map(|o| sim::observe::ObjId { who: 0, o });
    let pans = ids.map(|id| {
        d.app.feel.pan_to = None;
        d.app.centre_on_building(id);
        d.app.feel.pan_to.expect("a pan")
    });
    assert_ne!(pans[0], pans[1]);
    let (who, prefs) = (d.app.input.player, d.app.input.prefs.prefs);
    let laid = frame::column::laid(d.app.world.runner.sim(), who, prefs, 1920);
    for id in ids {
        d.app.input.take(ids.to_vec(), true);
        d.app.feel.pan_to = None;
        let of = laid.iter().find(|(e, _)| (e.who, e.o) == (id.who, id.o));
        let (x, y) = of.expect("its button").1.centre();
        d.click(MouseButton::Left, x, y);
        assert_eq!(d.app.input.selection, ids);
        assert_eq!(d.app.feel.pan_to, Some(pans[0]), "{id:?}'s button");
    }
}

fn column_photographed(d: &Driver) {
    let Some(photo) = frame::tests::photo_named("2026-12-23-item-5595", "run2924-4528") else {
        return;
    };
    let size = (1920, 1080);
    let t = frame::column::compose(&d.app.world, &d.app.input, size);
    let sim = d.app.world.runner.sim();
    let laid = frame::column::laid(sim, d.app.input.player, d.app.input.prefs.prefs, size.0);
    let rows: Vec<[usize; 2]> = laid
        .iter()
        .map(|(_, r)| {
            let (l, t0, r, b) = corners(*r);
            let rect = (l - 2, t0 - 2, r + 2, b + 2);
            let near = t.as_ref().map(|(t, at)| {
                let (n, near) = frame::tests::within_two(&photo, t, *at, &[rect]);
                assert_eq!(n, 65 * 43);
                near
            });
            [65 * 43, near.unwrap_or(0)]
        })
        .collect();
    println!("RUN2924_COLUMN: {rows:?}");
    assert_eq!(rows, RUN2924_COLUMN);
}

/// The disband's picture, its type poked in the original: no packet holds
/// one (5617a).
fn disband_pictured(d: &Driver) {
    let frame = frame::console_frame(&d.app.world, 0).expect("the art");
    let art = frame.slot_art.as_ref().expect("the slots' art");
    let e = frame::column::Entry {
        who: 0,
        o: 2000,
        what: frame::column::What::Disband,
        progress: (0, 1),
    };
    let sim = d.app.world.runner.sim();
    let f = frame::column::face(sim, &d.app.world.names, art, &e);
    let (page, cell) = f.picture.expect("a picture");
    assert!(std::ptr::eq(page, art.page("TEX_ORDERS_0").expect("it")));
    assert_eq!(cell, (434, 0, 61, 39));
}

/// Ours' face for each of `run`'s rows beside the original's. The bar was
/// laid a draw before the packet's frame (§141), so ours, off the operands
/// of the frame itself, is its width or one more.
fn faces_equal(run: &str, d: &Driver, game: &sim::Sim, seat: sim::Player) {
    let Some((_, rows)) = DRAWN.iter().find(|r| r.0 == run) else {
        return;
    };
    let frame = frame::console_frame(&d.app.world, 0).expect("the art");
    let art = frame.slot_art.as_ref().expect("the slots' art");
    let ours = frame::column::laid(game, seat, d.app.input.prefs.prefs, 1920);
    assert_eq!(ours.len(), rows.len(), "run{run}");
    let agree = rows.iter().filter(|(who, o, (page, l, t), progress, bar)| {
        let e = ours.iter().find(|(e, _)| (e.who, e.o) == (*who, *o));
        let e = &e.expect("the button").0;
        let f = frame::column::face(game, &d.app.world.names, art, e);
        let cell = f.picture.is_some_and(|(p, c)| {
            art.page(page).is_some_and(|q| std::ptr::eq(p, q)) && c == (*l, *t, 61, 39)
        });
        let same = cell
            && f.outline == OUTLINES[usize::from(*who)]
            && progress.is_none_or(|p| p == e.progress)
            && f.bar.is_some_and(|w| w == *bar || w == bar + 1);
        println!(
            "run{run} {who}/{o} {same}: cell {cell} {:?} {:?} bar {:?} of {bar}",
            f.outline, e.progress, f.bar
        );
        same
    });
    assert_eq!(agree.count(), rows.len(), "run{run}: the faces");
}

/// `TeamColor::get_unit@008c2db0` run for the eight leaders of run2268.
const OUTLINES: [[u8; 3]; 8] = [
    [255, 0, 0],
    [34, 82, 255],
    [255, 0, 255],
    [0, 208, 0],
    [255, 255, 0],
    [0, 255, 255],
    [255, 255, 255],
    [255, 105, 0],
];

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

/// **A groups line presses `0x30` or `0x66` plus its slot, whatever key that
/// is** (item 5620, §137.4): the slot counts every seat's eighteen, so a
/// later seat's line is some other key. The original's, run on 144 slots by
/// left and right, with shift and without, on run1164's packet: seat 1's key
/// 0 is F9, its key 1 F10, the game menu, its key 3 F12, which turns the page
/// the click was on; seat 4's F4 and F6 are the game's speed and its F7 the
/// citizens' cycle; seats 2, 3 and 7 press nothing.
#[test]
fn a_later_seat_s_groups_line_presses_its_slot_s_key() {
    use frame::score::Spot;
    let Some(mut d) = stood(&RUN1575) else {
        return;
    };
    // The menu, the diplomacy screen, the page, whether hidden, the orders
    // minted and the selection, each a click from the groups page.
    type After = (bool, bool, u32, bool, usize, usize);
    let after = |d: &mut Driver, minted: usize| -> After {
        let i = &d.app.input;
        let out = (
            i.menu,
            d.app.diplomacy.open,
            i.stat_mode,
            i.stats_hidden,
            d.app.minted.len() - minted,
            i.selection.len(),
        );
        d.app.input.menu = false;
        d.app.diplomacy.close();
        (d.app.input.stat_mode, d.app.input.stats_hidden) = (GROUPS, false);
        d.app.input.take(vec![], false);
        out
    };
    d.app.input.stat_mode = GROUPS;
    d.app.input.player = 1;
    let none: After = (false, false, GROUPS, false, 0, 0);
    let mut click = |key: u16, button: MouseButton, shift: bool| {
        let spots = frame::score_spots(&d.app.world, &d.app.input, (1920, 1080));
        let of = spots.iter().find(|s| s.0 == Spot::Group(18 + key));
        let r = of.expect("the key's line").1;
        let minted = d.app.minted.len();
        d.move_to(r.x + r.w / 2, r.y + r.h / 2);
        d.app.input.mods.shift = shift;
        d.press(button);
        d.release(button);
        assert_eq!(d.app.input.mods.shift, shift, "the held keys stand");
        d.app.input.mods.shift = false;
        after(&mut d, minted)
    };
    let page = |page: u32| -> After { (false, false, page, false, 0, 0) };
    let (left, right) = (MouseButton::Left, MouseButton::Right);
    assert_eq!(click(1, left, false), (true, false, GROUPS, false, 0, 0));
    assert_eq!(click(0, left, false), (false, true, GROUPS, false, 0, 0));
    assert_eq!(click(3, left, false), page(DIPLOMACY));
    assert_eq!(click(3, left, true), page(TECHNOLOGY));
    assert_eq!(click(3, right, true), page(TECHNOLOGY));
    // Ctrl F12 and ctrl F9 have no entry; ctrl F10 is the objectives', which
    // ours has none of.
    for key in [0, 1, 3] {
        assert_eq!(click(key, right, false), none, "ctrl, key {key}");
    }
    for key in 4..10 {
        for (button, shift) in [(left, false), (left, true), (right, false), (right, true)] {
            assert_eq!(click(key, button, shift), none, "key {key}");
        }
    }
    // The seats this lobby has no leader for, by the slot alone and the
    // console on the first, as the original was run.
    d.app.input.player = 0;
    let mut line = |seat: u16, key: u16, right: bool| {
        let minted = d.app.minted.len();
        d.app.group_line(seat * 18 + key, right);
        after(&mut d, minted)
    };
    assert_eq!(line(4, 13, false), (false, false, GROUPS, false, 1, 0));
    assert_eq!(line(4, 15, false), (false, false, GROUPS, false, 1, 0));
    assert_eq!(line(4, 13, true), none, "ctrl =");
    assert_eq!(line(4, 16, false).5, 1, "a citizen");
    for seat in [2, 3, 7] {
        for key in 0..18 {
            assert_eq!(line(seat, key, false), none, "seat {seat}, key {key}");
            assert_eq!(line(seat, key, true), none, "seat {seat}, key {key}");
        }
    }
}

/// **A click on a line of the groups page is its key** (item 5604,
/// §137.4; `on_spot_left_click@007f0cb0`'s kind 1 and
/// `on_spot_right_click@007f0db0`): left recalls the group, right stores
/// the selection, and shift with a right click is the shift press alone,
/// which stores nothing. A right click on a line of another page is none.
#[test]
fn a_click_on_a_groups_line_presses_its_key() {
    use frame::score::Spot;
    let Some(mut d) = stood(&RUN1575) else {
        return;
    };
    d.app.input.stat_mode = GROUPS;
    let at = |d: &Driver, key: u16| {
        let spots = frame::score_spots(&d.app.world, &d.app.input, (1920, 1080));
        let of = spots.iter().find(|s| s.0 == Spot::Group(key));
        let r = of.expect("the key's line").1;
        (r.x + r.w / 2, r.y + r.h / 2)
    };
    let click = |d: &mut Driver, key: u16, button: MouseButton| {
        let (x, y) = at(d, key);
        let n = d.app.minted.len();
        d.move_to(x, y);
        d.press(button);
        d.release(button);
        let sent = d.app.minted[n..].iter();
        let of = sent.flat_map(|o| &o.2);
        of.filter_map(|c| match *c {
            rondata::commands::Command::Hotkey { group, clear, .. } => Some((group, clear)),
            _ => None,
        })
        .collect::<Vec<_>>()
    };
    // F1 holds the capital from the first frame.
    assert_eq!(click(&mut d, 10, MouseButton::Left), []);
    let capital = d.app.input.selection.clone();
    assert!(d.app.input.building && capital.len() == 1, "{capital:?}");
    assert_eq!(click(&mut d, 1, MouseButton::Right), [(1, 0)]);
    d.app.input.mods.shift = true;
    assert_eq!(click(&mut d, 2, MouseButton::Right), []);
    d.app.input.mods.shift = false;
    assert_eq!(d.app.input.selection, capital);
    d.app.input.stat_mode = TECHNOLOGY;
    let spots = frame::score_spots(&d.app.world, &d.app.input, (1920, 1080));
    let (n, r) = (d.app.minted.len(), spots[0].1);
    d.move_to(r.x + r.w / 2, r.y + r.h / 2);
    d.press(MouseButton::Right);
    d.release(MouseButton::Right);
    assert_eq!(d.app.minted.len(), n);
}
