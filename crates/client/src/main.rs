//! **The client: first pixels** (`docs/RENDERER.md` §3.6, §6 item 5; item
//! 4036). A window over the free runner's game on the Aztec Modern pair:
//! the terrain heightfield in flat land-type colours, each figure's decoded
//! mesh at its draw-list anchor and facing, untextured, at the camera the
//! original held on run1559b's frame 3294 — the observer's view with a debug
//! overlay, and nothing else (§7.2 items 7 and 8).
//!
//! ```text
//! client [--install DIR] [--logs DIR] [--frame N] [--size WxH]
//!        [--still OUT.bmp] [--frames N] [--play] [--trace OUT.json] [--record OUT.rcx]
//!        [--look X,Y] [--zoom F] [--silhouette OUT.bmp] [--rest]
//!        [--lobby] [--headless] [--page-still OUT.bmp] [--select O[,O…]] [--fog]
//!        [--paused TICK]
//!        [--debug-lines]
//!        [--page-of CAPTURE] [--seat TRIBE]… [--nation SEAT=TRIBE]… [--team SEAT=TEAM]…
//! client --read-trace SESSION.json
//! ```
//!
//! `--lobby` in a window opens on **the lobby page** (`lobby`, item 4184):
//! the start's choices, set with the arrows and the keyboard, and Enter on
//! its last row starts the game from them through `FreeRunner::from_choices`
//! and runs it to `--frame`. With `--still`, `--headless` or `--silhouette`
//! there is no page and no person, and `--lobby` builds the minted script's
//! lobby, the harness lobby's choices from the install alone (item 4780):
//! a lobby's game reads nothing under `--logs`. `--page-still OUT.bmp` writes the page itself.
//! `--page-of CAPTURE` sets the page to that capture's lobby by the page's
//! own keys (item 4215): in a window the page opens on it, and with
//! `--still` or `--headless` the game starts from it at once. With
//! `--record OUT.rcx --headless` it records that game idle to `--frame`
//! and draws nothing (item 4413). `--seat TRIBE` adds a computer seat of
//! that nation and `--team SEAT=TEAM` sets a seat's team, each by the
//! page's own keys after the capture's lobby, seats first, in the order
//! given (item 4527, the fifth battery's seats and team). `--nation
//! SEAT=TRIBE` sets a seat's nation after the seats are added, so seat 0,
//! the human, takes one (item 5406, `docs/RECGAME.md` §196).
//!
//! `--still` draws one frame off-screen and writes it; otherwise a window
//! opens (arrows pan, `+`/`-` and PageDown/PageUp zoom, space plays at the
//! lobby's speed, Escape cancels or opens the menu, F10 opens it, ctrl Q
//! asks to leave the game; the original's keys, `docs/PLAY.md` P6), and
//! `--frames N` quits after N presented frames. `--headless` draws the
//! `--frames N` frames off-screen with no window, each waited on, and is
//! the session the clock's ceilings bound (`render::clock`, item 4161). `--silhouette` scores the
//! frame's silhouettes against run1559b's photograph (`silhouette`) and
//! writes the picture of the scoring. Each figure is drawn posed at its
//! animation slot and clock (item 4067, the default since item 4069);
//! `--rest` draws it in its model's rest pose. `--select` selects slot 0's
//! objects before `--still` draws, and the still carries the HUD (`hud`,
//! item 4197): the window always does. Every session writes its
//! trace (`trace`), and `--read-trace` prints the clock it holds.
//! `--fog` draws slot 0's fog on the main view and the minimap
//! (`minimap::fog`, item 4624), as the original does with the display's
//! reveal off; a lobby's game draws it without asking (item 4844,
//! [`fog_default`]). `--debug-lines` draws the frame, clock and camera lines
//! and the plain resources line over the top bar (item 4844).
//!
//! The simulation stays headless: this crate depends on `sim`, `rondata`
//! and `render`, and none of them on it (`tests::the_sim_takes_no_graphics`).

mod app;
mod audio;
mod borders;
mod cursor;
// The console window's own keys (item 5470, `docs/CLIENT_INPUT.md` §104).
mod console;
mod dead;
// The diplomacy screen: its state and handlers (item 5329,
// `docs/CLIENT_INPUT.md` §52), wired into the window (item 5333, §54).
mod diplomacy;
// `--drive FILE` (item 5389, `docs/CLIENT_INPUT.md` §78): the window's
// events read off a file, a still at each name.
mod drive;
mod edge;
mod editbox;
mod endwin;
mod event_walk;
mod expose;
mod farms;
mod fire;
mod frame;
mod goods;
mod gpu;
mod ground;
mod hilite;
mod hotkeys;
mod hud;
mod input;
mod kept;
mod lobby;
mod minimap;
mod oil;
mod opening;
mod overlay;
mod pace;
mod particle;
mod patch;
#[cfg(test)]
mod play;
mod playfeel;
mod recording;
mod roads;
// Item 4398's first act: the outline's geometry, read by its row; the
// draw that consumes it outside the tests is the item's second half.
#[cfg(test)]
mod placing;
#[cfg_attr(not(test), allow(dead_code))]
mod selection;
mod shadows;
mod silhouette;
mod snowcap;
mod surf;
mod tint;
mod trace;
mod trees;
mod weathering;
mod wholekey;
mod world;

#[cfg(test)]
mod driven;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;
use trace::{Clock, Session};
use winit::application::ApplicationHandler;
use winit::event::{ElementState, KeyEvent, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::window::{Window, WindowId};
use world::World;

/// **The pinned camera**: the game's own on run1559b's packet at logger
/// frame 3294 on this lobby (`tools/render/packet_points.py`, the
/// `state 0` line, bits as it prints them) — the default zoom, tilt 60,
/// dir 45, parallel, looking at (2104.28, 30816), beside the human's
/// capital — at the packet's 1920×1080: the camera of the photograph the
/// same take made of the same frame (`docs/RUNS.md`, run1559b). run1441's
/// packet of the same frame of the same game held (3168, 29744.68): the
/// camera is not a function of the frame (`docs/RENDERER.md` §3.6).
pub fn pinned_camera() -> render::Camera {
    let f = f32::from_bits;
    render::Camera {
        zoom_distance: f(0x46a2_f59c),
        camera_scale: f(0x3f80_0000),
        tilt_angle: f(0x4270_0000),
        dir_angle: f(0x4234_0000),
        loc_x: f(0x4503_847c),
        loc_y: f(0x46f0_c000),
        loc_x_adjust: f(0x8000_0000),
        loc_y_adjust: f(0x8000_0000),
        loc_z_adjust: 0.0,
        angle: f(0x4234_0000),
        near_plane: f(0x45cd_eb38),
        far_plane: f(0x470d_a61b),
        view_ratio: f(0x3f10_2222),
        parallel: true,
        parallel_distance: f(0x4622_f59c),
    }
}

/// **The pinned camera's sprite scale** (item 4076): `Camera::fixed_zooms[6]`
/// (`+0x338`), the nearest zoom, and `Game::game_sprite_scale` (`+0x928`),
/// read off run1559b's packet at logger frame 3294 beside
/// [`pinned_camera`]'s fields: 13905.87 and 1.0. A building's sprite is
/// drawn at `(int) fixed_zooms[6] · game_sprite_scale / (int) zoom_distance`
/// (`render::draw::sprite_at`), 13905 / 20858 at the default zoom.
pub const PINNED_SPRITE_ZOOM: (f32, f32) = (13905.87, 1.0);

/// The screen the camera's matrix is read at: `graphsys`'s on the packet.
pub fn pinned_screen() -> render::Screen {
    render::Screen {
        scaled_xs: 1920,
        scaled_ys: 1080,
        natural_ratio: f32::from_bits(0x3f80_1e57),
        console_y: 0,
    }
}

struct Args {
    install: PathBuf,
    logs: PathBuf,
    frame: i64,
    /// Whether `--frame` was given. A still with none is frame 3294, the
    /// photographs'; a game the page starts with none starts at its start
    /// (item 5389, `docs/CLIENT_INPUT.md` §78.6).
    frame_named: bool,
    size: (u32, u32),
    still: Option<PathBuf>,
    record: Option<PathBuf>,
    /// Where the menu's SAVE GAME writes and LOAD GAME reads (item 5318):
    /// `--saves DIR`, else [`recording::saves_dir`].
    saves: PathBuf,
    /// Where every game started is kept (item 5500, §114): `--kept DIR`,
    /// else for a window [`kept::beside`] the saves. `None`, a drive's or a
    /// test's with no `--kept`: games are not kept.
    kept: Option<PathBuf>,
    /// Where ctrl alt S's shot is written (item 5376, `docs/CLIENT_INPUT.md`
    /// §75): `--screenshots DIR`, else [`shots_dir`].
    screenshots: PathBuf,
    frames: Option<u64>,
    play: bool,
    /// Whether live window audio playback is enabled (`--no-audio` disables).
    audio: bool,
    trace: PathBuf,
    /// Look at another point, or closer: the camera's `loc` and its
    /// `parallel_distance` divided by the zoom.
    look: Option<(f32, f32)>,
    zoom: f32,
    /// Score the frame's silhouettes against the photograph and write the
    /// picture of the scoring (`silhouette`, item 4038).
    silhouette: Option<PathBuf>,
    /// Pose the figures (`world::World::pose`, item 4067).
    pose: bool,
    /// Draw the buildings' addons (`world::World::addons`, item 4768);
    /// `--no-addons` turns them off, `--addon-ms N` pins their clock.
    addons: bool,
    addon_ms: Option<u32>,
    /// Draw the buildings as their sprites (`world::World::sprites`, item
    /// 4076); `--zbuffer` draws the depth model instead.
    sprites: bool,
    /// Draw the map's trees (`world::World::trees`, item 4080);
    /// `--no-trees` leaves them out.
    trees: bool,
    /// Texture the figures (`world::World::textured`, item 4099); `--tint`
    /// draws the owners' debug tint instead.
    textured: bool,
    /// Draw the ground in its land kind's debug colour
    /// (`world::World::debug_ground`, item 4127), not its texture.
    debug_ground: bool,
    /// The debug lines over the top of the screen (item 4844):
    /// `--debug-lines`.
    debug_lines: bool,
    /// Light each land corner by its own normal and vertex colour
    /// (`world::World::set_land_light`, item 4217); on by default since
    /// item 4292, `--land-flat` turns it off.
    land_light: bool,
    /// Draw each range at the flat N·L in place of its own normals
    /// (`world::World::set_mountain_light`, item 4269); off by default.
    mountain_flat: bool,
    /// Walk the minted script's lobby, built from its choices
    /// (`rondata::free::FreeRunner::from_lobby`, item 4145), in place of
    /// the pair's game: the lobby a person's orders are counted on.
    lobby: bool,
    /// Draw `--frames N` frames off-screen, with no window (item 4161).
    headless: bool,
    /// Write the lobby page, as the window opens on it, and quit (item 4184).
    page_still: Option<PathBuf>,
    /// The page set to this capture's lobby (a name under `--logs`) by its
    /// own keys, and the game started from it (item 4215): in a window the
    /// page opens on it; off-screen the game starts at once.
    page_of: Option<String>,
    /// `--set NAME=VALUE`: a setting pressed on a `--page-of` page before
    /// its seats are added (item 5080: `MAP_SIZE=3`, the Standard map).
    sets: Vec<(usize, u8)>,
    /// Seats added to the `--page-of` lobby, by nation (item 4527).
    seats: Vec<u8>,
    /// Nations set on the `--page-of` lobby after its seats are added,
    /// `(seat, tribe)`: seat 0 is the human's (item 5406).
    nations: Vec<(usize, u8)>,
    /// Teams set on the `--page-of` lobby, `(seat, team)` (item 4527).
    teams: Vec<(usize, i32)>,
    /// Slot 0's objects selected before `--still` draws, with the HUD
    /// (item 4197): `--select O[,O…]`.
    select: Vec<i16>,
    /// The still drawn under a standing pause at this `graphic_tick`
    /// (item 4943): `--paused TICK`; the bar's clock reads `PAUSED`, or
    /// nothing on the blink's off half.
    paused: Option<i64>,
    /// Draw slot 0's fog (item 4624, [`world::World::fog`]): `--fog`.
    fog: bool,
    /// `--drive FILE` (item 5389, `docs/CLIENT_INPUT.md` §78): the window's
    /// events read off FILE and delivered with no window, a still at each
    /// name it gives, under `--drive-out DIR` (else beside FILE).
    drive: Option<PathBuf>,
    drive_out: Option<PathBuf>,
    /// `--prefs FILE` (or `RON_PREFS`; item 5420, `docs/CLIENT_INPUT.md`
    /// §83): a `rise2.ini` whose mouse thresholds the strokes are tested
    /// against ([`input::ClickDrag::load`]); none, the loader's fallbacks.
    prefs: Option<PathBuf>,
    /// **Ours' `Console::cheat_keys`** (item 5472, `docs/CLIENT_INPUT.md`
    /// §106; DECISIONS 205 §4): `` ` `` and shift `` ` `` (entries 2 and 3,
    /// `SYSTEM_TOGGLE_DEBUG_CONSOLE`) toggle the console only under it, as
    /// the original's `Console::exec_keymap@007c2ce0` case 2 to 4 does; a
    /// retail game holds it at 0. `--cheat-keys`, or `CheatKeys=1` in the
    /// app's settings file ([`app::SETTINGS`]); off by default.
    cheat_keys: bool,
    /// **Ours' `StartConsole`** (item 5472, §106): the console's line opens
    /// when a game starts, as `Game::solo_checks@00588110` shows the
    /// original's console window at game start under `StartConsole=1`.
    /// `--start-console`, or `StartConsole=1` in the app's settings file;
    /// off by default.
    start_console: bool,
}

/// The arguments `args` as the command line gives them (item 5292: the
/// headless driver builds its `Args` here, as `main` does).
fn parse_from(args: impl IntoIterator<Item = String>) -> Result<Args, String> {
    let mut a = Args {
        install: std::env::var_os("RON_INSTALL")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("game")),
        logs: world::gamelog_dir(),
        frame: 3294,
        frame_named: false,
        size: (1920, 1080),
        still: None,
        record: None,
        saves: recording::saves_dir(),
        kept: None,
        screenshots: shots_dir(),
        frames: None,
        play: false,
        look: None,
        zoom: 1.0,
        silhouette: None,
        pose: true,
        addons: true,
        addon_ms: None,
        sprites: true,
        trees: true,
        textured: true,
        debug_ground: false,
        debug_lines: false,
        land_light: true,
        mountain_flat: false,
        lobby: false,
        headless: false,
        page_still: None,
        page_of: None,
        sets: Vec::new(),
        seats: Vec::new(),
        nations: Vec::new(),
        teams: Vec::new(),
        fog: false,
        drive: None,
        drive_out: None,
        prefs: std::env::var_os("RON_PREFS").map(PathBuf::from),
        cheat_keys: false,
        start_console: false,
        select: Vec::new(),
        paused: None,
        audio: true,
        trace: std::env::temp_dir().join(format!("attrition-client-{}.json", std::process::id())),
    };
    let mut initial_frame = None;
    let mut it = args.into_iter();
    while let Some(k) = it.next() {
        let mut v = || it.next().ok_or(format!("{k} wants a value"));
        match k.as_str() {
            "--install" => a.install = v()?.into(),
            "--prefs" => a.prefs = Some(v()?.into()),
            "--logs" => a.logs = v()?.into(),
            "--frame" => initial_frame = Some(v()?.parse().map_err(|e| format!("--frame: {e}"))?),
            "--size" => {
                let s = v()?;
                let (w, h) = s.split_once('x').ok_or("--size WxH")?;
                a.size = (
                    w.parse().map_err(|e| format!("--size: {e}"))?,
                    h.parse().map_err(|e| format!("--size: {e}"))?,
                );
            }
            "--still" => a.still = Some(v()?.into()),
            "--frames" => a.frames = Some(v()?.parse().map_err(|e| format!("--frames: {e}"))?),
            "--play" => a.play = true,
            "--rest" => a.pose = false,
            "--no-addons" => a.addons = false,
            "--addon-ms" => {
                a.addon_ms = Some(v()?.parse().map_err(|e| format!("--addon-ms: {e}"))?)
            }
            "--zbuffer" => a.sprites = false,
            "--no-trees" => a.trees = false,
            "--tint" => a.textured = false,
            "--debug-ground" => a.debug_ground = true,
            "--debug-lines" => a.debug_lines = true,
            "--land-light" => a.land_light = true,
            "--land-flat" => a.land_light = false,
            "--mountain-flat" => a.mountain_flat = true,
            "--record" => a.record = Some(v()?.into()),
            "--saves" => a.saves = v()?.into(),
            "--kept" => a.kept = Some(v()?.into()),
            "--screenshots" => a.screenshots = v()?.into(),
            "--lobby" => a.lobby = true,
            "--fog" => a.fog = true,
            "--drive" => a.drive = Some(v()?.into()),
            "--drive-out" => a.drive_out = Some(v()?.into()),
            "--headless" => a.headless = true,
            "--page-still" => a.page_still = Some(v()?.into()),
            "--page-of" => a.page_of = Some(v()?),
            "--set" => {
                let s = v()?;
                let (name, value) = s.split_once('=').ok_or("--set NAME=VALUE")?;
                let setting = rondata::lobby::SETTINGS
                    .iter()
                    .position(|k| *k == name)
                    .ok_or(format!("--set: no setting {name}"))?;
                a.sets
                    .push((setting, value.parse().map_err(|e| format!("--set: {e}"))?));
            }
            "--seat" => a
                .seats
                .push(v()?.parse().map_err(|e| format!("--seat: {e}"))?),
            "--nation" => {
                let s = v()?;
                let (seat, tribe) = s.split_once('=').ok_or("--nation SEAT=TRIBE")?;
                a.nations.push((
                    seat.parse().map_err(|e| format!("--nation: {e}"))?,
                    tribe.parse().map_err(|e| format!("--nation: {e}"))?,
                ));
            }
            "--team" => {
                let s = v()?;
                let (seat, team) = s.split_once('=').ok_or("--team SEAT=TEAM")?;
                a.teams.push((
                    seat.parse().map_err(|e| format!("--team: {e}"))?,
                    team.parse().map_err(|e| format!("--team: {e}"))?,
                ));
            }
            "--select" => {
                a.select = v()?
                    .split(',')
                    .map(|o| o.trim().parse().map_err(|e| format!("--select {o}: {e}")))
                    .collect::<Result<_, _>>()?
            }
            "--paused" => a.paused = Some(v()?.parse().map_err(|e| format!("--paused: {e}"))?),
            "--no-audio" => a.audio = false,
            "--cheat-keys" => a.cheat_keys = true,
            "--start-console" => a.start_console = true,
            "--silhouette" => a.silhouette = Some(v()?.into()),
            "--zoom" => a.zoom = v()?.parse().map_err(|e| format!("--zoom: {e}"))?,
            "--look" => {
                let s = v()?;
                let (x, y) = s.split_once(',').ok_or("--look X,Y")?;
                a.look = Some((
                    x.parse().map_err(|e| format!("--look: {e}"))?,
                    y.parse().map_err(|e| format!("--look: {e}"))?,
                ));
            }
            "--trace" => a.trace = v()?.into(),
            "--read-trace" => {
                let text = std::fs::read_to_string(v()?).map_err(|e| e.to_string())?;
                let c = Clock::read(&text).ok_or("no `frame zero` mark in the trace")?;
                let (cause, cause_ms) = c.slowest_cause.clone().unwrap_or_default();
                println!(
                    "CLOCK client: {:.0} ms to frame zero, {:.0} ms to first pixels; {} frames, \
                     p99 {:.2} ms, slowest {:.2} ms (frame {}, {cause} {cause_ms:.2} ms); \
                     peak RSS {} MiB (sampled)",
                    c.to_frame_zero_ms,
                    c.to_first_pixels_ms,
                    c.frames,
                    c.p99_frame_ms,
                    c.max_frame_ms,
                    c.slowest_frame,
                    c.peak_rss_kib / 1024
                );
                std::process::exit(0);
            }
            _ => return Err(format!("unknown argument {k}")),
        }
    }
    if a.page_of.is_none()
        && !(a.seats.is_empty() && a.nations.is_empty() && a.teams.is_empty() && a.sets.is_empty())
    {
        return Err("--set, --seat, --nation and --team add to a --page-of lobby".into());
    }
    if a.drive.is_some()
        && (a.still.is_some() || a.headless || a.silhouette.is_some() || a.page_still.is_some())
    {
        return Err(
            "--drive is a window's session: no --still, --headless, --silhouette or --page-still"
                .into(),
        );
    }
    if a.drive_out.is_some() && a.drive.is_none() {
        return Err("--drive-out names where a --drive writes".into());
    }
    a.frame_named = initial_frame.is_some();
    a.frame = initial_frame.unwrap_or(if a.record.is_some() { 1 } else { 3294 });
    if let Some(path) = &a.record {
        a.lobby = true;
        // Off-screen, a recording is a lobby page's idle game (item 4413):
        // `--headless --page-of CAPTURE` starts it at once, no person.
        let idle = a.headless && a.page_of.is_some();
        if (a.headless && !idle)
            || a.still.is_some()
            || a.silhouette.is_some()
            || a.page_still.is_some()
        {
            return Err("--record needs a windowed lobby, or --headless --page-of".into());
        }
        recording::check_paths(path, &a.trace)?;
    }
    Ok(a)
}

/// **`--nation SEAT=TRIBE` reaches the page's seat** (item 5406): the
/// flag parses to its pair and asks for a `--page-of` lobby, as `--seat`.
#[cfg(test)]
#[test]
fn the_nation_flag_parses_and_asks_for_a_page() {
    let argv = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let a = parse_from(argv(&[
        "--page-of",
        "x.txt",
        "--nation",
        "0=17",
        "--nation",
        "3=2",
    ]))
    .expect("parses");
    assert_eq!(a.nations, [(0, 17), (3, 2)]);
    assert!(parse_from(argv(&["--nation", "0=17"])).is_err());
    assert!(parse_from(argv(&["--page-of", "x.txt", "--nation", "17"])).is_err());
}

/// The scene's triangles at the client's state, the overlay with them.
struct Built {
    figures: world::Soup,
    textured: Vec<world::TexturedMesh>,
    /// The trees' textured faces (item 4173).
    trees: Vec<world::TexturedMesh>,
    sprites: Vec<world::SpriteDrawing>,
    /// The shadows (item 4182), one mesh a decal texture.
    shadows: Vec<world::TexturedMesh>,
    /// The burning buildings' particles (item 4233), one mesh a blend.
    particles: Vec<particle::ParticleMesh>,
    overlay: (Vec<[f32; 3]>, Vec<[f32; 3]>),
    /// The selected buildings' bands (items 4401, 4421), a layer an alpha.
    underlay: Vec<gpu::ScreenLayer>,
    /// The cities' plates (item 4410), the screen pass's layers.
    screen: Vec<gpu::ScreenLayer>,
    /// The wheat boxes and their texture (item 4650, §6.1).
    wheat: Option<(farms::WheatMesh, std::sync::Arc<render::silhouette::Mips>)>,
}

/// The diplomacy screen's text scale: the lobby page's (item 5333).
const DIPLOMACY_SCALE: i32 = 2;

/// `S_FEEDBACK`'s key in `Data/soundglobals.xml` ([`App::play_feedback`]).
const FEEDBACK_SOUND: &str = "FEEDBACK";
/// `S_COLLAPSE_INTERFACE`'s key in `Data/soundglobals.xml` ([`App::toggle_strip`]).
const COLLAPSE_SOUND: &str = "COLLAPSE_INTERFACE";
/// `S_PREF_CHANGE`'s key in `Data/soundglobals.xml` ([`App::play_pref_change`]).
const PREF_CHANGE_SOUND: &str = "PREF_CHANGE";

/// Transient interactive overlays drawn only in live window sessions (never
/// on `--still`, `--headless`, or `--silhouette`).
struct LiveOverlay<'a> {
    marquee: Option<playfeel::Marquee>,
    pings: &'a mut Vec<playfeel::OrderPing>,
    now_ms: u64,
    /// The diplomacy screen's lines while it is open (item 5333), drawn
    /// over everything at [`diplomacy::origin`].
    diplomacy: Vec<String>,
    /// The help's level the tooltip reads its help at (item 5400, §80).
    verbosity: i32,
    /// The end window is open (item 5416, [`endwin`]).
    end: bool,
}

#[cfg(test)]
fn build(
    world: &mut World,
    camera: &render::Camera,
    size: (u32, u32),
    frame_ms: f64,
    hud: Option<&input::Input>,
) -> Built {
    build_live(world, camera, size, frame_ms, hud, None)
}

fn build_live(
    world: &mut World,
    camera: &render::Camera,
    size: (u32, u32),
    frame_ms: f64,
    hud: Option<&input::Input>,
    live: Option<LiveOverlay<'_>>,
) -> Built {
    let (figures, buildings, list) =
        world.draw_list(camera, &pinned_screen(), (size.0 as i32, size.1 as i32));
    let sprites = world.sprite_drawings(&buildings, &list, camera.zoom_distance);
    // Item 4233: the burning buildings' particles, where item 4201 laid
    // stand-ins.
    let particles = world.particle_meshes(&buildings, &list, camera);
    let shadows = world.shadow_meshes(&world.shadows(&figures, &list));
    let (figures, list) = world.with_corpses(
        figures,
        &buildings,
        camera,
        &pinned_screen(),
        (size.0 as i32, size.1 as i32),
    );
    let (mut figures, textured) = world.figure_meshes(&figures, &buildings, &list);
    let trees = world.tree_textured(&mut figures);
    let wheat = world.wheat_mesh();
    // Item 4844: the debug lines only when asked for.
    let mut overlay = if world.debug_lines {
        let lines = overlay::Lines {
            frame: world.runner.frame(),
            frame_ms,
            camera: *camera,
        }
        .text();
        overlay::triangles(&lines, (size.0 as i32, size.1 as i32), 2)
    } else {
        Default::default()
    };
    // The HUD (item 4197), over the debug overlay's quads.
    if let Some(input) = hud {
        let screen = (size.0 as i32, size.1 as i32);
        let mut p = overlay::Painter::new(screen);
        // The diplomacy screen (item 5333), over the HUD.
        let mut on_top = None;
        let scene = world.runner.scene(None);
        // What stands on a figure stands on it as drawn (`docs/PLAY.md`
        // P9): the rings and the rally lines read the drawn scene; the
        // ghost and the tooltip, which answer the sim, the scene itself.
        let drawn = world.as_drawn(scene.clone());
        let m = camera.to_screen_matrix();
        let project = |x: i32, y: i32, z: i32| {
            let a = render::camera::world_to_screen(&m, &pinned_screen(), x, y, z, Some(screen));
            (!a.off_screen).then_some((a.x, a.y))
        };
        // Item 4845: the boxes whose order the bar's cells take are not drawn.
        // Item 4970: the skull's press is the art's button. Item 5392:
        // a build page's cells while one is open.
        let cells = frame::laid_cells(world, input, screen);
        // Item 4864: the art's selected panel, where the frame is drawn,
        // writes a building's title; the plain panel then stands down.
        let art_panel = frame::console_frame(world, input.player).is_some()
            && frame::selected_panel(world, &input.selection)
                .is_some_and(|panel| !panel.title.is_empty() || !panel.group.is_empty());
        hud::paint(
            &mut p,
            input,
            &drawn,
            Some(world.runner.sim()),
            &world.names,
            screen,
            &project,
            world.debug_lines,
            &cells,
            frame::bar_laid(world, input.player),
            art_panel,
        );
        // The placement's ghost (item 4695), under the cursor while a
        // build is armed.
        let terrain = world.runner.terrain();
        let view = input::View {
            matrix: m,
            screen: pinned_screen(),
            size: Some(screen),
            scene: &scene,
            terrain: &terrain,
            sim: Some(world.runner.sim()),
            cells: &[],
            bar: false,
        };
        if let Some(g) = input.ghost(&view) {
            hud::paint_ghost(&mut p, &g, &project);
        }
        if let Some(live) = live {
            playfeel::paint_rally_points(
                &mut p,
                &input.selection,
                input.player,
                world.runner.sim(),
                &drawn,
                &terrain,
                &project,
            );
            playfeel::paint_pings(&mut p, live.pings, live.now_ms, &project);
            if let Some(m) = live.marquee {
                playfeel::paint_marquee(&mut p, m);
            }
            if let Some(tip) = playfeel::tooltip_for_hover(
                input.hover,
                &cells,
                &world.names,
                &scene,
                world.runner.sim(),
                input.player,
                live.verbosity,
            ) {
                playfeel::paint_tooltip(&mut p, &tip, screen);
            }
            if input.menu {
                playfeel::paint_escape_menu(&mut p, screen, input.paused, input.hover);
            }
            if live.end {
                endwin::paint(
                    &mut p,
                    world.runner.sim(),
                    input.player,
                    screen,
                    input.hover,
                    input.prefs.prefs,
                );
            }
            if !live.diplomacy.is_empty() {
                on_top = Some(overlay::triangles_at(
                    &live.diplomacy,
                    screen,
                    DIPLOMACY_SCALE,
                    diplomacy::origin(screen),
                ));
            }
        }
        overlay.0.extend(p.pos);
        overlay.1.extend(p.col);
        if let Some((pos, col)) = on_top {
            overlay.0.extend(pos);
            overlay.1.extend(col);
        }
    }
    // Item 4581: the HUD's minimap, under the plates and the bars.
    // Item 4588: its overlays over it, the borders and the view's rectangle.
    let minimap: Vec<gpu::ScreenLayer> = hud
        .zip(world.minimap.as_ref())
        .map(|(input, back)| {
            let mut v = vec![minimap::layer(back, (size.0 as i32, size.1 as i32))];
            // `graphic_tick` taken as the frame: not established.
            let blink = world.runner.frame() & 8 != 0;
            v.extend(minimap::overlays(
                world,
                camera,
                size,
                &input.selection,
                blink,
            ));
            v
        })
        .unwrap_or_default();
    let underlay = hud.map_or_else(Default::default, |input| {
        selection::underlay(world, &input.selection)
    });
    // Item 4410: a city's plate wants its name, the founding one (item
    // 4418) or a rename's; a city with none draws no plate.
    let mut screen = selection::plates(world, camera, (size.0 as i32, size.1 as i32), &|c| {
        world.runner.sim().city_name(c).map(String::from)
    });
    // Item 4694: the minimap's window, the nation's art, over the map.
    let framed = hud.and_then(|input| frame::console_frame(world, input.player));
    let mut minimap = minimap;
    if let Some(f) = &framed {
        let line = frame::clock_line(world);
        let slots = hud.map_or_else(Vec::new, |input| frame::laid_slots(world, input));
        let sales = hud.map_or_else(Vec::new, |input| {
            frame::bar_sales(world, input.player, &slots)
        });
        let figures = hud.and_then(|input| frame::cap_figures(world, input.player, input.strip));
        let panel = hud.and_then(|input| frame::selected_panel(world, &input.selection));
        let caption = hud.and_then(|input| frame::caption(world, input.player));
        minimap.extend(f.layers(
            (size.0 as i32, size.1 as i32),
            line.as_deref(),
            &slots,
            &sales,
            figures,
            panel,
            caption.as_deref(),
            hud.is_some_and(|input| frame::idle_lit(world, input.player)),
        ));
        // Item 4761: the military tally above the bar's right end.
        if let Some(input) = hud {
            let lines = frame::tally_lines(world, input.player);
            minimap.extend(f.tally_layers((size.0 as i32, size.1 as i32), &lines));
        }
    }
    screen.splice(0..0, minimap);
    if let Some(input) = hud {
        screen.extend(selection::bars(
            world,
            camera,
            (size.0 as i32, size.1 as i32),
            &input.selection,
            selection::BAR_ZOOM_LEVEL,
        ));
    }
    Built {
        figures,
        textured,
        trees,
        sprites,
        shadows,
        particles,
        overlay,
        underlay,
        screen,
        wheat,
    }
}

/// One frame drawn, its phases spans of `session`: `scene` (the draw
/// list, the sprites, the figures' meshes and the trees), `ground` (the
/// heightfield and its textured meshes, rebuilt when the terrain moves)
/// and `gpu` (the uploads, the passes and the submit).
#[allow(clippy::too_many_arguments)]
fn draw(
    session: &Session,
    gpu: &gpu::Gpu,
    world: &mut World,
    target: Option<&wgpu::TextureView>,
    camera: &render::Camera,
    size: (u32, u32),
    frame_ms: f64,
    hud: Option<&input::Input>,
    live: Option<LiveOverlay<'_>>,
) -> Option<Vec<u8>> {
    let b = session.phase("scene", || {
        build_live(world, camera, size, frame_ms, hud, live)
    });
    let version = world.runner.terrain().version;
    world.set_screen(camera, size);
    let (patch_version, surf_version) = session.phase("ground", || {
        world.drawn_terrain();
        (world.patch_version(), world.surf_version())
    });
    let land_hdr = world.land_hdr();
    let surf_hdr = world.surf_hdr;
    let border_hdr = world.border_hdr;
    let band_hdr = world.band_hdr;
    let objects_before_water = world.objects_under_water;
    // Item 4624: the viewer's fog, when it is drawn.
    let fog = session.phase("fog", || world.fog_mesh());
    let (t, ground, patch) = world.drawn_terrain();
    let frame = gpu::Frame {
        terrain_version: version,
        terrain: (&t.positions, &t.colours),
        ground,
        patch,
        patch_version,
        surf_version,
        land_hdr,
        surf_hdr,
        border_hdr,
        band_hdr,
        objects_before_water,
        figures: (&b.figures.positions, &b.figures.colours),
        textured: &b.textured,
        trees: &b.trees,
        overlay: (&b.overlay.0, &b.overlay.1),
        underlay: &b.underlay,
        screen: &b.screen,
        sprites: &b.sprites,
        shadows: &b.shadows,
        particles: &b.particles,
        minimap: None,
        fog: fog.as_ref().map(|(m, v)| (&**m, *v)),
        wheat: b.wheat.as_ref().map(|(m, t)| (m, t)),
    };
    session.phase("gpu", || match target {
        Some(view) => {
            gpu.draw(view, size, camera, &frame);
            None
        }
        None => Some(gpu.still(size, camera, &frame)),
    })
}

/// **The client's still under a row** (item 4171; `docs/RENDERER.md`
/// §3.15): the frame [`draw`] draws, on its own device, from
/// `world` at `camera` — the scene [`build`] makes and the terrain
/// `drawn_terrain` gives — read back as `size`'s RGBA rows, top first, with
/// no debug overlay. A GPU is required, as the `clock` test's is.
#[cfg(test)]
pub(crate) fn still_of(
    world: &mut World,
    camera: &render::Camera,
    size: (u32, u32),
    order: gpu::SilhouetteOrder,
    format: wgpu::TextureFormat,
) -> Vec<u8> {
    still_selected(world, camera, size, order, format, &[])
}

/// [`still_of`] with slot objects `selection` selected (item 4401): their
/// underlays drawn, and no HUD, since the photograph's is masked.
#[cfg(test)]
pub(crate) fn still_selected(
    world: &mut World,
    camera: &render::Camera,
    size: (u32, u32),
    order: gpu::SilhouetteOrder,
    format: wgpu::TextureFormat,
    selection: &[sim::observe::ObjId],
) -> Vec<u8> {
    still_named(world, camera, size, order, format, selection, &|_| None)
}

/// [`still_selected`] with the cities' plates drawn (item 4410), each
/// city's name `names(city)`'s.
#[cfg(test)]
pub(crate) fn still_named(
    world: &mut World,
    camera: &render::Camera,
    size: (u32, u32),
    order: gpu::SilhouetteOrder,
    format: wgpu::TextureFormat,
    selection: &[sim::observe::ObjId],
    names: &dyn Fn(usize) -> Option<String>,
) -> Vec<u8> {
    still_minimap(world, camera, size, order, format, selection, names, false)
}

/// [`still_named`], with the HUD's minimap drawn over it when `minimap`
/// (item 4581): its background drawn first on the same GPU. The bar is
/// the window's own [`frame::laid_slots`], for an [`input::Input`] of the
/// console's seat holding `selection` (item 5427, the pass reader C's
/// F-7): **the limit** is that this `Input` has no page open, so a still
/// never shows a citizen's build page; a photograph of one needs an
/// `Input` passed in.
#[cfg(test)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn still_minimap(
    world: &mut World,
    camera: &render::Camera,
    size: (u32, u32),
    order: gpu::SilhouetteOrder,
    format: wgpu::TextureFormat,
    selection: &[sim::observe::ObjId],
    names: &dyn Fn(usize) -> Option<String>,
    minimap: bool,
) -> Vec<u8> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let mut gpu = gpu::Gpu::new(&instance, None, format)
        .unwrap_or_else(|e| panic!("the still needs a GPU: {e}"));
    gpu.silhouette_order = order;
    let back = minimap.then(|| minimap::background(world, &gpu));
    let b = build(world, camera, size, 0.0, None);
    let underlay = selection::underlay(world, selection);
    let mut screen = selection::plates(world, camera, (size.0 as i32, size.1 as i32), names);
    screen.extend(selection::bars(
        world,
        camera,
        (size.0 as i32, size.1 as i32),
        selection,
        selection::BAR_ZOOM_LEVEL,
    ));
    if let Some(back) = &back {
        screen.push(minimap::layer(back, (size.0 as i32, size.1 as i32)));
        // The still is the photograph's phase (item 4601).
        screen.extend(minimap::overlays(world, camera, size, selection, true));
        // Item 4694: the minimap's window over it.
        if let Some(f) = frame::console_frame(world, world::CONSOLE) {
            let line = frame::clock_line(world);
            let mut input = input::Input::new(world::CONSOLE);
            input.selection = selection.to_vec();
            let slots = frame::laid_slots(world, &input);
            let sales = frame::bar_sales(world, world::CONSOLE, &slots);
            let figures = frame::cap_figures(world, world::CONSOLE, input.strip);
            let panel = frame::selected_panel(world, selection);
            let caption = frame::caption(world, world::CONSOLE);
            screen.extend(f.layers(
                (size.0 as i32, size.1 as i32),
                line.as_deref(),
                &slots,
                &sales,
                figures,
                panel,
                caption.as_deref(),
                frame::idle_lit(world, world::CONSOLE),
            ));
            // Item 4761: the military tally.
            let lines = frame::tally_lines(world, world::CONSOLE);
            screen.extend(f.tally_layers((size.0 as i32, size.1 as i32), &lines));
        }
    }
    let version = world.runner.terrain().version;
    world.set_screen(camera, size);
    world.drawn_terrain();
    let (patch_version, surf_version) = (world.patch_version(), world.surf_version());
    let land_hdr = world.land_hdr();
    let surf_hdr = world.surf_hdr;
    let border_hdr = world.border_hdr;
    let band_hdr = world.band_hdr;
    let objects_before_water = world.objects_under_water;
    // Item 4624: the viewer's fog, when it is drawn.
    let fog = world.fog_mesh();
    let (t, ground, patch) = world.drawn_terrain();
    let frame = gpu::Frame {
        terrain_version: version,
        terrain: (&t.positions, &t.colours),
        ground,
        patch,
        patch_version,
        surf_version,
        land_hdr,
        surf_hdr,
        border_hdr,
        band_hdr,
        objects_before_water,
        figures: (&b.figures.positions, &b.figures.colours),
        textured: &b.textured,
        trees: &b.trees,
        overlay: (&[], &[]),
        underlay: &underlay,
        screen: &screen,
        sprites: &b.sprites,
        shadows: &b.shadows,
        particles: &b.particles,
        minimap: None,
        fog: fog.as_ref().map(|(m, v)| (&**m, *v)),
        wheat: b.wheat.as_ref().map(|(m, t)| (m, t)),
    };
    let rgba = gpu.still(size, camera, &frame);
    assert_eq!(
        rgba.len(),
        (size.0 * size.1 * 4) as usize,
        "the still reads back"
    );
    rgba
}

/// **Whose fog the main view and the minimap draw** (item 4844;
/// `docs/RENDERER.md` §6.28): slot 0's in a lobby's game, whose reveal is
/// the page's (`NORMAL` on every lobby so far) and never the display's
/// (`semaphore & 0x42`, which skips `TerrainOut::render_fow`); none in the
/// harness's pair, whose pool lanes all set `StartReveal=1`, unless
/// `--fog` asks.
fn fog_default(lobby: bool, asked: bool) -> Option<sim::Player> {
    (lobby || asked).then_some(0)
}

/// **The minimap's background, drawn once** (item 4581), as
/// `WorldMapBackground::render` draws it: at the window's start, for a game
/// the page starts, and for a `--still` with a HUD (item 4844).
fn lay_minimap(world: &mut World, gpu: &gpu::Gpu) {
    world.minimap = Some(minimap::background(world, gpu));
}

/// **The window's own frame, read back** (item 4844; `docs/RENDERER.md`
/// §6.28): the draw the window and `--still` share — [`draw`] with the HUD's
/// `input` — on its own device, as the binary's `--still` makes it.
#[cfg(test)]
pub(crate) fn still_window(
    world: &mut World,
    camera: &render::Camera,
    size: (u32, u32),
    input: &input::Input,
) -> Vec<u8> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let gpu = gpu::Gpu::new(&instance, None, wgpu::TextureFormat::Rgba8Unorm)
        .unwrap_or_else(|e| panic!("the still needs a GPU: {e}"));
    let session = Session::unsampled();
    let laid = world.minimap.take();
    lay_minimap(world, &gpu);
    let rgba = draw(
        &session,
        &gpu,
        world,
        None,
        camera,
        size,
        0.0,
        Some(input),
        None,
    )
    .expect("the still reads back");
    world.minimap = laid;
    assert_eq!(
        rgba.len(),
        (size.0 * size.1 * 4) as usize,
        "the still reads back"
    );
    rgba
}

/// **The lobby page drawn** (item 4184): its lines in the overlay's font
/// on an empty frame — no terrain, no figure — into `target`, or read back
/// when there is none.
fn draw_page(
    gpu: &gpu::Gpu,
    target: Option<&wgpu::TextureView>,
    page: &lobby::Page,
    size: (u32, u32),
) -> Option<Vec<u8>> {
    let lines = page.lines(lobby::room(size.1 as i32));
    let overlay = overlay::triangles(&lines, (size.0 as i32, size.1 as i32), 2);
    let frame = gpu::Frame {
        terrain_version: u32::MAX,
        patch_version: u32::MAX,
        surf_version: u32::MAX,
        land_hdr: true,
        surf_hdr: true,
        border_hdr: true,
        band_hdr: true,
        objects_before_water: true,
        terrain: (&[], &[]),
        ground: &[],
        patch: &[],
        figures: (&[], &[]),
        textured: &[],
        trees: &[],
        overlay: (&overlay.0, &overlay.1),
        underlay: &[],
        screen: &[],
        sprites: &[],
        shadows: &[],
        particles: &[],
        minimap: None,
        fog: None,
        wheat: None,
    };
    let camera = pinned_camera();
    match target {
        Some(view) => {
            gpu.draw(view, size, &camera, &frame);
            None
        }
        None => Some(gpu.still(size, &camera, &frame)),
    }
}

/// Where ctrl alt S's shots go: `RON_SHOTS_DIR`, else `ScreenShots`
/// beside the saves (the original writes `.\ScreenShots`, under the
/// working directory, `Game::action_screen_shot@00588f00`).
fn shots_dir() -> PathBuf {
    std::env::var_os("RON_SHOTS_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let saves = recording::saves_dir();
            saves.parent().unwrap_or(&saves).join("ScreenShots")
        })
}

/// **Ctrl alt S's shot** (item 5376, §75): `rgba`'s rows written as a BMP
/// ([`gpu::bmp`]) to the next free `shot-NNNN.bmp` in `dir`, made if it
/// is not there. The original names its file by a time stamp
/// (`String::time_stamp`); ours numbers them, as the saves are numbered.
fn write_screenshot(dir: &Path, rgba: &[u8], size: (u32, u32)) -> Result<PathBuf, String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let n = (1..)
        .find(|n| !dir.join(format!("shot-{n:04}.bmp")).exists())
        .unwrap_or(1);
    let path = dir.join(format!("shot-{n:04}.bmp"));
    std::fs::write(&path, gpu::bmp(rgba, size)).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(path)
}

/// **A window the mouse's capture can name** (item 5482,
/// `docs/CLIENT_INPUT.md` §107): the main view's `Console`, the minimap's
/// `WorldMap`, the bar's windows and buttons, and a modal window, which
/// takes the mouse whole while it is open (items 5505 and 5517,
/// §115.4, §115.8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MouseWindow {
    Console,
    Minimap,
    /// A window of the bar's or the resources strip (item 5517, §115.8).
    Bar(frame::BarWindow),
    /// A button, by its rectangle: a cell of the bar's, a box of ours', or
    /// one the bar draws and ours does not press (§115.9).
    Button(hud::Rect),
    Modal(Modal),
}

/// **`Window::modal`** (item 5517, §115.8): the windows ours opens over a
/// game that end their opening in `Window::set_modal@00a55460`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Modal {
    /// `EndGameWin::exec` (§81).
    End,
    /// `MainMenuBase::exec@0059ac80` (§77.9).
    Menu,
    /// Ctrl Q's question, `Popup` 4 (`BasePop::exec`, §85).
    Quit,
    /// `ChatBox::exec` (§77.8); never ours' `~` line, `ConsoleWin`'s,
    /// which is a key capture alone (item 5445).
    Chat,
    /// `IFaceDiploBase::update_visibility@00801d00` (§77.8).
    Diplomacy,
}

struct App {
    /// The profile's mouse thresholds, loaded once at the start as
    /// `System::init@00599700` loads them (item 5420, §83): `--prefs`.
    click_drag: input::ClickDrag,
    /// Whether a control key is held (`ModifiersChanged`), for the hot
    /// keys (item 4270).
    ctrl: bool,
    session: Session,
    world: World,
    args: Args,
    camera: render::Camera,
    instance: wgpu::Instance,
    window: Option<(Arc<Window>, wgpu::Surface<'static>, gpu::Gpu)>,
    presented: u64,
    last_ms: f64,
    playing: bool,
    /// `MessageWin::cur_event` (item 5369, [`event_walk`]).
    events: event_walk::Walk,
    /// The play clock (item 4696, `pace`): the window steps the frames it
    /// answers due, at the lobby's speed, against `epoch`'s milliseconds.
    clock: pace::PlayClock,
    epoch: Instant,
    /// The building cycles' levels (item 5309).
    cycle_clock: playfeel::CycleClock,
    /// The pressed key's character without its modifiers (winit's
    /// `key_without_modifiers`): shift `.` is `>` and alt `.` another
    /// glyph, and the unit cycles key on the bare key (item 5324).
    bare_key: Option<char>,
    /// `GetKeyState(4)`, the middle button held (item 5505, §115.5): the
    /// console's wheel is then its middle click.
    middle_held: bool,
    /// `Camera::wheel_accum` under a formation drag, in notches, and when
    /// the last came (`Console::on_mouse_wheel@007ccfa0` :31-47): a
    /// trackpad's parts of a notch add up to one.
    wheel_accum: (f32, u64),
    /// The `~` console's window (item 5470, §104): its history,
    /// `previous` and ours' clipboard, kept across its lines.
    console_win: console::ConsoleWin,
    /// The key at hand is one the `~` console handed to the game
    /// ([`Self::modal_with_keys`]).
    forwarded: bool,
    /// Whether the last present stepped under the clock: a resume rebases
    /// it, so a pause or the page is never caught up.
    running: bool,
    recording: Option<recording::Recording>,
    /// The live game's own file, written as it goes on (item 5500, §114);
    /// `None` with no game, or when games are not kept.
    kept: Option<kept::Kept>,
    /// A `--record` file that could not be written: `main`'s exit code.
    record_failed: bool,
    /// The person's input (`input`, item 4145): slot 0's, and the cursor's
    /// last pixel.
    input: input::Input,
    cursor: (i32, i32),
    /// The pointer's cursor (P22, item 5308): the install's table, read
    /// once, each image made once, and the number shown.
    pointer: cursor::Pointer,
    /// Map presses remember whether any move crossed the threshold.
    left_down: Option<input::Stroke>,
    right_down: Option<input::Stroke>,
    /// **`Console::dragging`'s main-view bits** (item 5455,
    /// `docs/CLIENT_INPUT.md` §95): 1 the left, 2 the right, written as
    /// the original's four handlers write them. `Console::down@007cd8f0`
    /// ORs 1 into it on a left press that does not cycle the formation,
    /// and 2 on a right press over a counted select group (an empty one
    /// leaves it, item 5448); `on_left_up@007cde90` returns on 0 and 2
    /// and writes 0 on every other path; `on_right_up@007cd3c0` issues
    /// only from 2 and writes 0 on every path; `on_mouse_move@007cef20`
    /// measures the left stroke while bit 1 stands. The minimap's presses
    /// are `WorldMap`'s and leave it.
    dragging: u8,
    /// The left button went down on the minimap and is held (item 4581):
    /// the camera follows the cursor over it (`WorldMap::moving_cam`).
    minimap_held: bool,
    /// **`Window::mouse_capture`** (item 5482, §107.1 rows 1 to 7): the
    /// window a release is routed to ahead of the hit test. The console's
    /// press takes it when none stands (`Console::down@007cd8f0` :34-37)
    /// and either of its releases drops it at the head; the minimap's
    /// presses take it when none stands, its right release drops it and
    /// its left release drops it under `moving_cam`.
    mouse_capture: Option<MouseWindow>,
    /// **`Window::internal_capture`** (§107.1, row 9): the window of the
    /// last press, written by `Window::on_l_button_down@00a54e20` and its
    /// right sibling, cleared by either release. A press asks it ahead of
    /// `mouse_capture`; a release never does.
    internal_capture: Option<MouseWindow>,
    /// `WorldMap::down_x`/`down_y`: the pixel of the minimap's last right
    /// press (`on_right_down@008c7000`, §107.1 row 4), which a release it
    /// did not press reads; none before its first.
    map_down: Option<(i32, i32)>,
    /// The lobby page while it is up (item 4184), and the choices the
    /// world was opened from.
    page: Option<lobby::Page>,
    opened: Option<rondata::lobby::Choices>,
    /// Interactive camera controls (held arrows, edge scroll, middle-drag, zoom).
    feel: playfeel::CameraFeel,
    /// Transient ground order confirmation pulses.
    order_pings: Vec<playfeel::OrderPing>,
    /// Double-click tracker for select-all-visible-same-type.
    double_click: playfeel::DoubleClick,
    /// Live window audio engine (`None` under `--no-audio` or headless/tests).
    audio: Option<audio::AudioEngine>,
    /// The window is to close: Q, the menu's QUIT, Escape on the page.
    /// `window_event` hands it to the event loop (item 5292: the headless
    /// driver reads it where there is no loop).
    quit: bool,
    /// No window: the headless driver's size and clock (item 5292,
    /// `driven`); `None` under a window, which answers both itself.
    bare: Option<Bare>,
    /// No window, and a drive's stills to draw (item 5389): the device
    /// the window would hold, on no surface.
    off: Option<gpu::Gpu>,
    /// A left press shut the modal window it went down on: its release is
    /// that window's too (`docs/PLAY.md` P4). Ours', whose buttons there
    /// act at the press.
    menu_press: bool,
    /// The diplomacy screen (item 5333, `docs/CLIENT_INPUT.md` §54): F9
    /// opens it, a press on its lines is its buttons.
    diplomacy: diplomacy::Diplomacy,
    /// The end window over a game (item 5416, `docs/CLIENT_INPUT.md` §81).
    end: endwin::EndWin,
    /// Every order the diplomacy screen issued, in order: what the
    /// headless driver reads to say a click minted it (item 5333).
    #[cfg(test)]
    issued: Vec<rondata::recgame::Order>,
    /// Every event handed to the input layer, in order: what the headless
    /// driver reads to say a click reached the game (item 5292).
    #[cfg(test)]
    fed: Vec<input::Event>,
    /// Every order the input layer minted, in order (item 5372): what the
    /// headless driver reads to say a key issued it.
    #[cfg(test)]
    minted: Vec<rondata::recgame::Order>,
    /// The pointer's number poked, as `tools/recomp/mouse_capture.py`
    /// pokes `cursors.cursor` 14 (item 5482): a target under the pointer
    /// with none on the harness's opening screen.
    #[cfg(test)]
    pointer_poke: Option<i32>,
    /// The codes `Console::map_click@007c3b30` was handed: a test's.
    #[cfg(test)]
    map_clicks: Vec<i32>,
    /// A button's clicks by its button, 1 the left's and 2 the right's: a
    /// test's (item 5517).
    #[cfg(test)]
    button_clicks: Vec<u8>,
    /// The `S_COLLAPSE_INTERFACE`s asked for (item 5560).
    #[cfg(test)]
    collapses: usize,
    /// **The scene's `SCREENSHOT` flag** (item 5376, §75): ctrl alt S
    /// toggles it, as `exec_keymap`'s entry 9 toggles bit `0x12`; the next
    /// drawn frame is written by [`write_screenshot`] and toggles it back,
    /// as `Game::loop_render@005917e0` does after `action_screen_shot`.
    shot_owed: bool,
    /// **The `S_FEEDBACK` plays the window has asked for** (item 5397,
    /// §76.6): `exec_keymap`'s default arm plays it on a press of one of
    /// [`wholekey::DEFAULT`]'s keys. Counted with audio off, so a test
    /// reads it.
    #[cfg(test)]
    feedback: usize,
    /// **The `S_PREF_CHANGE` plays the window has asked for** (item 5400,
    /// §80): the help keys' arm plays it. Counted as [`App::feedback`] is.
    #[cfg(test)]
    pref_changes: usize,
    /// **The help's level, `player_profile.prefs.verbosity`** (item 5400,
    /// §80): a new profile's, [`rondata::help::DEFAULT_VERBOSITY`], until a
    /// help key sets it ([`wholekey::next_verbosity`]). A profile's, so a
    /// new game keeps it; the tooltip's help is read at it
    /// ([`hud::Names::help_at`]).
    verbosity: i32,
}

/// The headless driver's window: its inner size and its wall clock in
/// milliseconds since the epoch (item 5292).
#[derive(Clone, Copy, Debug)]
struct Bare {
    size: (i32, i32),
    ms: u64,
}

/// The leaders' names in the game `choices` open (item 5545, §117.6), none
/// without an install's roster.
fn names_of(install: &std::path::Path, choices: &rondata::lobby::Choices) -> Vec<String> {
    rondata::lobby::Roster::read(install)
        .map(|r| choices.names(&r))
        .unwrap_or_default()
}

impl App {
    /// The window's client over `world`, opened on `page` when there is
    /// one: `main`'s, and the headless driver's (item 5292).
    #[allow(clippy::too_many_arguments)]
    fn new(
        session: Session,
        world: World,
        args: Args,
        camera: render::Camera,
        instance: wgpu::Instance,
        page: Option<lobby::Page>,
        opened: Option<rondata::lobby::Choices>,
        audio: Option<audio::AudioEngine>,
    ) -> App {
        let roster = world.names.roster.clone();
        let volumes = world.volumes.clone();
        let build_volumes = world.build_volumes.clone();
        let good_volumes = world.good_volumes.clone();
        let item_volumes = world.item_volumes.clone();
        let reveal = world.fog.is_none();
        let chat_words = input::Input::words_of(&args.install);
        let names = opened.as_ref().map(|c| names_of(&args.install, c));
        let click_drag = args
            .prefs
            .as_deref()
            .map_or(input::ClickDrag::FALLBACKS, input::ClickDrag::load);
        App {
            click_drag,
            ctrl: false,
            session,
            world,
            playing: args.play,
            events: event_walk::Walk::default(),
            clock: pace::PlayClock::new(pace::speed_of(opened.as_ref()), 0),
            epoch: Instant::now(),
            cycle_clock: playfeel::CycleClock::default(),
            bare_key: None,
            middle_held: false,
            wheel_accum: (0.0, 0),
            forwarded: false,
            console_win: console::ConsoleWin::new(
                console::Clipboard::for_app(),
                console::words(&args.install),
            ),
            running: false,
            recording: None,
            kept: None,
            record_failed: false,
            args,
            camera,
            instance,
            window: None,
            presented: 0,
            last_ms: 0.0,
            input: input::Input {
                roster,
                volumes,
                build_volumes,
                good_volumes,
                item_volumes,
                reveal,
                chat_words,
                names: names.unwrap_or_default(),
                ..input::Input::new(0)
            },
            cursor: (0, 0),
            pointer: cursor::Pointer::default(),
            left_down: None,
            minimap_held: false,
            mouse_capture: None,
            internal_capture: None,
            map_down: None,
            right_down: None,
            dragging: 0,
            page,
            opened,
            feel: playfeel::CameraFeel::default(),
            order_pings: Vec::new(),
            double_click: playfeel::DoubleClick::default(),
            audio,
            quit: false,
            bare: None,
            off: None,
            menu_press: false,
            diplomacy: diplomacy::Diplomacy::default(),
            end: endwin::EndWin::default(),
            #[cfg(test)]
            issued: Vec::new(),
            #[cfg(test)]
            fed: Vec::new(),
            #[cfg(test)]
            minted: Vec::new(),
            #[cfg(test)]
            pointer_poke: None,
            #[cfg(test)]
            map_clicks: Vec::new(),
            #[cfg(test)]
            button_clicks: Vec::new(),
            #[cfg(test)]
            collapses: 0,
            shot_owed: false,
            #[cfg(test)]
            feedback: 0,
            #[cfg(test)]
            pref_changes: 0,
            verbosity: rondata::help::DEFAULT_VERBOSITY,
        }
    }

    /// A new world from the page: what the person held in the last game
    /// is not theirs in this one (`docs/PLAY.md` P3) — its selection and
    /// groups, its pause, its arms, a button or arrow held, a ping.
    fn forget_the_last_game(&mut self) {
        self.input = input::Input {
            roster: self.world.names.roster.clone(),
            volumes: self.world.volumes.clone(),
            build_volumes: self.world.build_volumes.clone(),
            good_volumes: self.world.good_volumes.clone(),
            item_volumes: self.world.item_volumes.clone(),
            // The display reveal (item 5437, §88.4): no fog drawn is
            // `semaphore & 0x42`, under which A's search sees all.
            reveal: self.world.fog.is_none(),
            mods: self.input.mods,
            // The chat box is one window for the program's life (§109.7).
            chat_result: self.input.chat_result,
            chat_words: std::mem::take(&mut self.input.chat_words),
            // The profile's, which the original keeps between games.
            strip: self.input.strip,
            // The person's own seat: a console on another leader is the last
            // game's (§116.9).
            ..input::Input::new(world::CONSOLE)
        };
        self.left_down = None;
        self.right_down = None;
        self.dragging = 0;
        self.minimap_held = false;
        self.mouse_capture = None;
        self.internal_capture = None;
        self.map_down = None;
        self.menu_press = false;
        self.diplomacy.close();
        self.end = endwin::EndWin::default();
        self.feel.middle_drag = None;
        self.feel.arrows.clear();
        self.feel.keypad.clear();
        self.order_pings.clear();
        self.double_click.reset();
        self.events = event_walk::Walk::default();
    }

    /// The recording's last tick: an order the person gave on the frame
    /// about to be stepped is stepped into it, unless a standing pause
    /// holds it (the window's exit and the menu's lobby).
    fn settle_recording(&mut self) {
        if let Some(rec) = &self.recording
            && rec.pending(self.world.runner.frame())
        {
            if self.input.paused {
                eprintln!(
                    "saving through the last completed tick; orders waiting for resume were not applied"
                );
            } else {
                self.world.runner.step();
            }
        }
    }

    /// **The live game over**, by whichever end: its recording settled, its
    /// own file closed on its last frame (item 5500, §114), and `--record`'s
    /// file saved and the flag spent: the path holds this game, and no later
    /// Start opens another over it (`docs/PLAY.md` P3). The page's note says
    /// what became of it. With no game live it does nothing, so an end that
    /// runs twice closes once.
    fn close_recording(&mut self) -> Option<String> {
        self.settle_recording();
        let rec = self.recording.take()?;
        let last = self.world.runner.frame();
        let kept = self.kept.take().map(|k| k.close(&rec.snapshot(last)));
        if let Some(Err(e)) = &kept {
            eprintln!("keeping the game: {e}");
        }
        // A game recorded with no `--record` has no other file to close.
        let Some(shown) = self.args.record.take().map(|p| p.display().to_string()) else {
            return kept.map(|k| match k {
                Ok(path) => format!(
                    "GAME KEPT: {}",
                    path.file_name().unwrap_or_default().to_string_lossy()
                ),
                Err(e) => format!("GAME NOT KEPT: {e}"),
            });
        };
        Some(match rec.save(last) {
            Ok(()) => format!("RECORDING SAVED: {shown}. THE NEXT GAME IS NOT RECORDED"),
            Err(e) => {
                eprintln!("recording: {e}");
                self.record_failed = true;
                format!("RECORDING NOT SAVED: {e}")
            }
        })
    }

    /// **The live game given a file of its own** (item 5500, §114), under
    /// the profile's `RECORD_GAMES`, as `Game::run@00584590:257` asks it
    /// before `RecordGame::init_record`: `args.kept`'s directory, `None`
    /// where games are not kept. Its first write is due at once.
    fn keep_game(&mut self) {
        let on = self.input.prefs.prefs & endwin::RECORD_GAMES != 0;
        self.kept = match (&self.args.kept, &self.recording) {
            (Some(dir), Some(_)) if on => Some(kept::Kept::new(dir)),
            _ => None,
        };
        self.keep_on();
    }

    /// The running game's file written again when that is due.
    fn keep_on(&mut self) {
        let frame = self.world.runner.frame();
        if let (Some(kept), Some(rec)) = (&mut self.kept, &self.recording)
            && kept.is_due(frame)
        {
            kept.write(rec.snapshot(frame));
        }
    }

    /// The window's inner size, or the driver's.
    /// **The camera a fight is heard round** (`docs/PLAY.md` P27): the live
    /// camera, the nearest of the fixed zooms and the window's width, which
    /// `AudioEngine::poll_in` culls a hit and a death against. One function
    /// so that a test reads what `tick` hands the engine.
    fn listener(&self) -> audio::AudioListener {
        audio::AudioListener::from_camera(&self.camera, self.world.sprite_zoom.0, self.size())
    }

    /// The window's device, or a drive's (item 5389).
    fn device(&self) -> Option<&gpu::Gpu> {
        self.window
            .as_ref()
            .map(|(_, _, g)| g)
            .or(self.off.as_ref())
    }

    fn size(&self) -> Option<(i32, i32)> {
        match &self.window {
            Some((w, ..)) => {
                let s = w.inner_size();
                Some((s.width as i32, s.height as i32))
            }
            None => self.bare.map(|b| b.size),
        }
    }

    /// Milliseconds since the epoch: the wall clock's, or the driver's.
    fn now_ms(&self) -> u64 {
        match self.bare {
            Some(b) => b.ms,
            None => u64::try_from(self.epoch.elapsed().as_millis()).unwrap_or(u64::MAX),
        }
    }

    fn configure(&self, surface: &wgpu::Surface<'_>, gpu: &gpu::Gpu, size: (u32, u32)) {
        surface.configure(
            &gpu.device,
            &wgpu::SurfaceConfiguration {
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                format: gpu.format(),
                width: size.0.max(1),
                height: size.1.max(1),
                present_mode: wgpu::PresentMode::AutoVsync,
                desired_maximum_frame_latency: 2,
                alpha_mode: wgpu::CompositeAlphaMode::Auto,
                view_formats: vec![],
                color_space: wgpu::SurfaceColorSpace::Auto,
            },
        );
    }

    /// A note under the page's rows.
    fn page_note(&mut self, note: String) {
        if let Some(page) = &mut self.page {
            page.note = Some(note);
        }
    }

    /// Handle an outcome produced by a lobby key press or mouse click.
    fn apply_page_outcome(&mut self, outcome: lobby::Outcome) {
        let Some(choices) = self.page.as_ref().map(|p| p.choices.clone()) else {
            return;
        };
        match outcome {
            lobby::Outcome::Event(e) => println!("LOBBY {e:?}"),
            lobby::Outcome::Refused(e, why) => println!("LOBBY refused {e:?}: {why}"),
            lobby::Outcome::Nothing => {}
            lobby::Outcome::Start => {
                if self.opened.as_ref() != Some(&choices) {
                    let game = world::Game::Page(Box::new(choices.clone()));
                    match World::open_game(&self.args.install, &self.args.logs, game) {
                        Ok(w) => {
                            self.adopt_world(w);
                            self.opened = Some(choices.clone());
                        }
                        Err(e) => {
                            self.page_note(e);
                            return;
                        }
                    }
                }
                // The still's default frame is no game's start (§78.6): a
                // Start with no `--frame` opens on the game's own.
                let mut frame = if self.args.frame_named {
                    self.args.frame
                } else {
                    0
                };
                // Every window game is recorded (item 5318): `--record`
                // names a file for its end, and the menu's SAVE GAME
                // writes it so far. A lobby the window cannot record (no
                // person in slot 0) still starts, with no save.
                let leader = self.input.leader_options(0);
                let opened = match &self.args.record {
                    Some(path) => recording::Recording::open(
                        path,
                        &choices,
                        &self.args.install,
                        leader.clone(),
                    ),
                    None => {
                        recording::Recording::begin(&choices, &self.args.install, leader.clone())
                    }
                };
                match opened {
                    Ok(recording) => {
                        self.recording = Some(recording);
                        self.world.runner.issue(&(0, 0, vec![leader]));
                        frame = frame.max(1);
                    }
                    Err(e) if self.args.record.is_some() => {
                        eprintln!("recording: {e}");
                        self.page_note(e);
                        return;
                    }
                    Err(e) => println!("not recorded, no save: {e}"),
                }
                self.session
                    .phase("run to the frame", || self.world.run_to(frame));
                println!("LOBBY start, at frame {}", self.world.runner.frame());
                self.play_from(&choices);
            }
        }
    }

    /// A new world on the window: the old one's display switches, its
    /// minimap, its lights and the start's camera, and the last game's
    /// hold forgotten (the page's Start and the menu's LOAD GAME).
    fn adopt_world(&mut self, mut w: World) {
        w.pose = self.world.pose;
        w.sprites = self.world.sprites;
        w.trees = self.world.trees;
        w.textured = self.world.textured;
        w.debug_ground = self.world.debug_ground;
        w.debug_lines = self.world.debug_lines;
        w.fog = fog_default(true, self.args.fog);
        // Item 4844: the new game's own minimap.
        if let Some(gpu) = self.device() {
            lay_minimap(&mut w, gpu);
        }
        w.set_land_light(self.args.land_light);
        w.set_mountain_light(!self.args.mountain_flat);
        let opening = opening::camera(&w.runner.scene(Some(0)), &w.runner.terrain());
        (self.camera.loc_x, self.camera.loc_y) = (opening.loc_x, opening.loc_y);
        self.world = w;
        self.forget_the_last_game();
    }

    /// The window handed to the game at its lobby's speed, the page down.
    fn play_from(&mut self, choices: &rondata::lobby::Choices) {
        self.input.names = names_of(&self.args.install, choices);
        self.world.speed = pace::speed_of(Some(choices));
        self.clock = pace::PlayClock::new(self.world.speed, 0);
        self.playing = true;
        self.running = false;
        self.input.menu = false;
        self.page = None;
        self.keep_game();
        // Ours' `StartConsole` (item 5472, §106): `Game::solo_checks`
        // shows the console window at the game's start.
        if self.args.start_console {
            self.input.line = Some(String::new());
            self.input.console = true;
        }
    }

    /// **The menu's SAVE GAME** (item 5318, `docs/CLIENT_INPUT.md` §46): the
    /// recording so far, written to the next free file in the saves
    /// directory; the game goes on.
    fn save_game(&mut self) -> Result<PathBuf, String> {
        let rec = self.recording.as_ref().ok_or("this game is not recorded")?;
        std::fs::create_dir_all(&self.args.saves)
            .map_err(|e| format!("{}: {e}", self.args.saves.display()))?;
        let path = recording::next_save(&self.args.saves);
        let frame = self.world.runner.frame();
        let n = rec.save_to(&path, frame)?;
        println!(
            "SAVED {n} input packages through frame {frame}: {}",
            path.display()
        );
        Ok(path)
    }

    /// **The menu's LOAD GAME** (item 5318): the newest save replayed to
    /// its last frame and the window handed back on it. A `--record` game
    /// it replaces is saved to its file first, as RETURN TO LOBBY does.
    fn load_game(&mut self) -> Result<PathBuf, String> {
        let path = recording::newest_save(&self.args.saves)
            .ok_or_else(|| format!("no saved game in {}", self.args.saves.display()))?;
        let loaded = recording::load(&path, &self.args.install, &self.args.logs)?;
        let _ = self.close_recording();
        self.adopt_world(loaded.world);
        self.recording = Some(loaded.recording);
        self.opened = Some(loaded.choices.clone());
        self.play_from(&loaded.choices);
        println!(
            "LOADED {} at frame {}",
            path.display(),
            self.world.runner.frame()
        );
        Ok(path)
    }

    /// **The end window opened** (item 5416, §81): `process_end_game`
    /// hides the game menu and the other windows, and `EndGameWin::exec`
    /// releases every modal window before its own: the chat line, the
    /// rename box, the diplomacy screen and ctrl Q's question. The chat
    /// line's release sends what it holds unless the last line closed with
    /// Escape (item 5480, §109.5, F41: [`input::Input::release`]), issued
    /// as the diplomacy screen's orders are. The `~` console's line stays
    /// (item 5458, §98): it is `ConsoleWin`, a key capture and never
    /// modal, and nothing on the end window's path writes
    /// `Window::key_capture`.
    fn end_opened(&mut self) {
        self.input.menu = false;
        self.input.quitting = false;
        self.modal_holds_mouse();
        let frame = self.world.runner.frame() as i32;
        let viewer = Some(self.input.player);
        let (scene, terrain) = (self.world.runner.scene(viewer), self.world.runner.terrain());
        let view = input::View {
            matrix: self.camera.to_screen_matrix(),
            screen: pinned_screen(),
            size: self.size(),
            scene: &scene,
            terrain: &terrain,
            sim: Some(self.world.runner.sim()),
            cells: &[],
            bar: false,
        };
        // A diplomacy screen's own line is dropped: the screens'
        // `on_modal_end` is the empty function, `ChatBox`'s alone sends
        // (run, item 5552, §122.1).
        let on_a_screen = self.diplomacy.chat_screen() != input::ChatScreen::Shut;
        self.input.chat_screen = input::ChatScreen::Shut;
        let sent = self.input.release(frame, &view);
        if let Some(order) = sent.filter(|_| !on_a_screen) {
            self.issue_minted(order);
        }
        self.diplomacy.close();
    }

    /// **`Options::exec@007188c0`'s `OPTION_MENU`** (:312 to :323; item
    /// 5497, §117.2): `EndGameWin::exec` once the game is decided or the
    /// console's leader has the defeated bit, else the game menu. `exec`'s
    /// first test is `Window::modal == &end_game_win`, then out (item 5526,
    /// §119.1): the window open with nothing over it is left as it stands. A
    /// chat box, the diplomacy screen or ctrl Q's question opened over it
    /// from the `~` console is `modal` in its place, and `exec` runs again.
    fn option_menu(&mut self) {
        let over = self.input.under.is_some() || self.diplomacy.open || self.input.quitting;
        if self.end.open && !over {
            return;
        }
        let defeated = &self.world.runner.sim().leaders.defeated;
        let beaten = defeated.get(usize::from(self.input.player));
        self.input.menu = true;
        if self.decided() || beaten.copied().unwrap_or(false) {
            self.end.exec(self.input.prefs.prefs);
            self.end_opened();
        }
    }

    /// What the end window's button or key asks: Examine Map shuts it,
    /// Quit leaves the game for the page, and View Playback is refused by
    /// name (F40).
    fn end_act(&mut self, act: endwin::Act) {
        match act {
            endwin::Act::Close => {}
            endwin::Act::Leave => self.return_to_lobby(),
            endwin::Act::NoViewer => {
                println!("END refused View Playback: no viewer of the game just played yet");
            }
        }
    }

    /// A mouse button on the open end window (item 5497, §117.4): a left
    /// press holds the button under it (`Window::internal_capture`), and
    /// the release over that same button is its click. Any other button's
    /// press or release drops the hold.
    fn end_mouse(&mut self, left: bool, down: bool, at: (i32, i32)) {
        let over = self
            .size()
            .and_then(|size| endwin::hit(size, at.0, at.1))
            .filter(|_| left);
        let held = std::mem::replace(&mut self.end.held, over.filter(|_| down));
        if !down
            && over.is_some()
            && held == over
            && let Some(b) = over
            && let Some(act) = self.end.press(b)
        {
            self.end_act(act);
        }
    }

    /// The game ends and the page opens (`docs/PLAY.md` P3): the menu's
    /// RETURN TO LOBBY, and ctrl Q answered. Its recording is saved now,
    /// never replaced by the next Start's, and that Start opens a new world
    /// even on the same choices.
    fn return_to_lobby(&mut self) {
        self.input.menu = false;
        self.playing = false;
        let note = self.close_recording();
        if let Ok(roster) = rondata::lobby::Roster::read(&self.args.install) {
            let page = match &self.opened {
                Some(choices) => lobby::Page::on(choices.clone(), roster),
                None => lobby::Page::new(roster).unwrap_or_else(|_| {
                    lobby::Page::on(
                        rondata::lobby::Choices::blank(),
                        rondata::lobby::Roster::read(&self.args.install).expect("roster"),
                    )
                }),
            };
            self.page = Some(page);
            if let Some(page) = &mut self.page {
                page.note = note;
            }
        }
        self.opened = None;
    }

    /// A key on the lobby page: Escape quits, Enter on its last row starts
    /// the game from its choices; every other key is the page's.
    fn page_key(&mut self, key: &Key) {
        let k = match key {
            Key::Named(NamedKey::Escape) => {
                self.quit = true;
                return;
            }
            Key::Named(NamedKey::ArrowUp) => lobby::Key::Up,
            Key::Named(NamedKey::ArrowDown) => lobby::Key::Down,
            Key::Named(NamedKey::ArrowLeft) => lobby::Key::Left,
            Key::Named(NamedKey::ArrowRight) => lobby::Key::Right,
            Key::Named(NamedKey::Enter) => lobby::Key::Enter,
            Key::Named(NamedKey::Backspace) => lobby::Key::Backspace,
            Key::Named(NamedKey::Space) => lobby::Key::Char(' '),
            Key::Character(c) => match c.chars().next() {
                Some(ch) => lobby::Key::Char(ch),
                None => return,
            },
            _ => return,
        };
        let outcome = match self.page.as_mut() {
            Some(page) => page.key(k),
            None => return,
        };
        self.apply_page_outcome(outcome);
    }

    /// A mouse click on the lobby page: left-click activates or increments a
    /// row (and clicks Start), right-click decrements a setting row.
    fn page_click(&mut self, y: i32, right: bool) {
        let Some(screen_h) = self.size().map(|(_, h)| h.max(0) as usize) else {
            return;
        };
        let scale = 2usize;
        let room = lobby::room(screen_h as i32);
        let outcome = {
            let Some(page) = self.page.as_mut() else {
                return;
            };
            // The rows stay under the pointer (§78.6).
            page.hold(room);
            let line_count = page.lines(room).len();
            let Some(line_idx) = playfeel::lobby_line_at(y, line_count, scale as i32) else {
                return;
            };
            let Some(row_idx) = page.row_at_line(room, line_idx) else {
                return;
            };
            page.click_row(row_idx, right)
        };
        self.apply_page_outcome(outcome);
    }

    fn key(&mut self, key: &Key) {
        if self.page.is_some() {
            return self.page_key(key);
        }
        // The end window takes every key (item 5416, §81) but the console's:
        // `Window::get_key_window@00a4f5b0` asks `key_capture` ahead of
        // the modal window, and the `~` console's line is `ConsoleWin`'s
        // capture (item 5458, §98).
        let console = self.input.console && self.input.line.is_some();
        if self.end.open && console {
            // A key the capture takes clears `Window::focus` (item 5492,
            // §111).
            self.end.captured_key();
        }
        // Ctrl Q's question, while up, is asked first: it is `BasePop::
        // current_popup`, the key window ahead of the modal one
        // (`get_key_window` :13 to :26, a reading; item 5552, §122.4). Under
        // the console a key is the console's, and the game's if forwarded.
        if self.input.quitting && !console {
            return self.question_key(key);
        }
        if self.end.open && !console {
            // Space and Tab reach the focused button (item 5475, §108),
            // each key compared whole (item 5492, §111).
            let vk = wholekey::virtual_key(key, self.bare_key).unwrap_or(0);
            let k = endwin::EndKey::of(wholekey::whole(vk, self.input.mods));
            if let Some(act) = self.end.key(k) {
                self.end_act(act);
            }
            return;
        }
        // The chat entry line (item 4250, `docs/CLIENT_INPUT.md` §12): open,
        // it takes every typed key, Return sends it and Escape closes it.
        if self.input.line.is_some() {
            if console {
                return self.console_key(key);
            }
            // `ChatBox::on_key_click@0093d760` compares Enter, Escape and
            // F10 whole, F10 in Escape's arm; every other key is the edit
            // box's (item 5496, §109.7). The rename popup is another window.
            if self.input.renaming.is_none() {
                let (ch, vk) = self.typed(key);
                match vk {
                    0x0d => self.input(input::Event::Enter),
                    0x1b | 0x79 => self.input(input::Event::Escape),
                    // A character's key that sends no `WM_CHAR`.
                    _ if ch == 0 && matches!(key, Key::Character(_)) => {}
                    _ => self.input.edit(ch, vk, &mut self.console_win.clipboard),
                }
                return;
            }
            let ev = match key {
                Key::Named(NamedKey::Enter) => Some(input::Event::Enter),
                Key::Named(NamedKey::Escape) => Some(input::Event::Escape),
                Key::Named(NamedKey::Backspace) => Some(input::Event::Backspace),
                Key::Named(NamedKey::Space) => Some(input::Event::Key(' ')),
                Key::Character(c) => c.chars().next().map(input::Event::Key),
                _ => None,
            };
            if let Some(ev) = ev {
                self.input(ev);
            }
            return;
        }
        self.game_key(key);
    }

    /// The question ctrl Q asked takes the keys until it is answered:
    /// Enter leaves the game for the page, Escape stays, each compared
    /// whole (`Popup::on_key_click@007c1960`); a key it declines goes no
    /// further, the popup being modal (`Window::key_down_event`). An end
    /// window under it goes with the game.
    fn question_key(&mut self, key: &Key) {
        let vk = wholekey::virtual_key(key, self.bare_key).unwrap_or(0);
        match wholekey::whole(vk, self.input.mods) {
            0x0d => {
                self.input.quitting = false;
                self.end.open = false;
                self.return_to_lobby();
            }
            0x1b => self.input.quitting = false,
            _ => {}
        }
    }

    /// **`ConsoleWin::on_key_click@007d5fb0`** on the `~` console's line
    /// (item 5470, `docs/CLIENT_INPUT.md` §104): the key's character and
    /// its whole virtual key to [`console::ConsoleWin::key`], and its
    /// outcome here. Enter runs the line (`parse_cmd`, ours' words through
    /// [`input::Input::console_line`]) and opens a new empty line, the
    /// console kept; a key the window declines is ours' game key.
    fn console_key(&mut self, key: &Key) {
        let (ch, vk) = self.typed(key);
        // A character's key that sends no `WM_CHAR` (ctrl and a digit) is
        // `on_key_down`'s alone, which declines it: nothing (§104.5).
        if ch == 0 && matches!(key, Key::Character(_)) {
            return;
        }
        let mut line = self.input.line.clone().unwrap_or_default();
        match self.console_win.key(&mut line, ch, vk) {
            console::Outcome::Kept => self.input.line = Some(line),
            console::Outcome::Entered => {
                // The line as typed is still `Input::line`: Enter's event
                // runs it and shuts it, and the window opens the next.
                self.input(input::Event::Enter);
                self.input.line = Some(String::new());
                self.input.console = true;
            }
            console::Outcome::Hide => self.input.hide_console(),
            console::Outcome::Forward => {
                // `MiscAccess::console->on_key_down`: ours' game keys, as
                // with no line open. The console is a key capture, so its
                // line stands whatever the game key did with the lines, and
                // a line the key opened stands under it (item 5495, §104.5).
                // A chat key over an open box closes it (§109.7).
                if vk & 0xffff == 0x0d && self.input.chat_again() {
                    return;
                }
                let held = self.input.line.take();
                self.input.console = false;
                self.forwarded = true;
                self.game_key(key);
                self.forwarded = false;
                if self.input.console {
                    // `Console::exec_keymap@007c2ce0`'s toggle (entry 4, alt
                    // F1): the window is up, so it hides.
                    self.input.hide_console();
                    return;
                }
                if let Some(opened) = self.input.line.take() {
                    self.input.under = Some((opened, self.input.renaming.take()));
                }
                self.input.line = held;
                self.input.console = true;
            }
        }
    }

    /// The character a key types into an entry line (0 for none), as its
    /// `WM_CHAR`, and its whole virtual key.
    fn typed(&self, key: &Key) -> (u32, i32) {
        let mods = self.input.mods;
        // `~` is shift's character on the `` ` `` key (`VK_OEM_3`), and a
        // press with no bare key beside it names the key all the same.
        let vk = match (key, self.bare_key) {
            (Key::Character(c), None) if c.as_str() == "~" => 0xc0,
            _ => wholekey::virtual_key(key, self.bare_key).unwrap_or(0),
        };
        let vk = wholekey::whole(vk, mods);
        let named = match key {
            Key::Named(NamedKey::Space) => Some(0x20),
            Key::Named(NamedKey::Enter) => Some(0x0d),
            Key::Named(NamedKey::Backspace) => Some(console::back(mods.ctrl)),
            Key::Named(NamedKey::Tab) => Some(0x09),
            Key::Named(NamedKey::Escape) => Some(0x1b),
            Key::Named(_) => Some(0),
            _ => None,
        };
        let text = match key {
            Key::Character(c) => self.bare_key.filter(|_| mods.ctrl).or(c.chars().next()),
            _ => None,
        };
        (console::char_of(named, text, mods.ctrl), vk)
    }

    /// **Whether a formation drag stands now**
    /// (`Console::is_dragging_formation@007c62c0`): `dragging` exactly 2,
    /// and [`input::Input::cycles_form`]'s tests of the group and the
    /// stroke. The left press, the wheel and the anchor's keys ask it.
    fn dragging_formation(&self) -> Option<(bool, i32)> {
        let dragged = self.right_down.filter(|_| self.dragging == 2)?.dragged;
        let cursor = self.pointer_number();
        self.input
            .cycles_form(dragged, cursor, Some(self.world.runner.sim()))
            .then_some((dragged, cursor))
    }

    /// A key of [`input::anchor_step`]'s under a formation drag (item 5505, §115.5):
    /// taken, and the drag's anchor moved. A modal window has the keys
    /// ahead of the console (`Window::get_key_window@00a4f5b0`).
    fn anchor_key(&mut self, key: &Key) -> bool {
        let vk = wholekey::virtual_key(key, self.bare_key);
        let step = vk.and_then(|vk| input::anchor_step(wholekey::whole(vk, self.input.mods)));
        let Some(step) = step else {
            return false;
        };
        if self.modal().is_some() || self.dragging_formation().is_none() {
            return false;
        }
        let from = self.under_view(|input, view| input.nudge(view, step));
        if let (Some(right), Some(from)) = (&mut self.right_down, from) {
            right.origin = from;
        }
        true
    }

    /// The input layer's own step under the view a press is minted with.
    fn under_view<T>(&mut self, f: impl FnOnce(&mut input::Input, &input::View) -> T) -> T {
        let viewer = Some(self.input.player);
        let size = self.size();
        let (scene, terrain) = (self.world.runner.scene(viewer), self.world.runner.terrain());
        let view = input::View {
            matrix: self.camera.to_screen_matrix(),
            screen: pinned_screen(),
            size,
            scene: &scene,
            terrain: &terrain,
            sim: Some(self.world.runner.sim()),
            cells: &[],
            bar: false,
        };
        f(&mut self.input, &view)
    }

    /// Whether the original's lookup finds an entry for a whole key on this
    /// selection ([`input::Input::finds`]).
    fn finds(&mut self, whole: i32) -> bool {
        self.under_view(|input, view| input.finds(whole, view))
    }

    /// The keys with no entry line open: the game's (`Console::on_key_down`).
    fn game_key(&mut self, key: &Key) {
        // Ahead of the keymap (`Console::on_key_down@007cc210` :89).
        if self.anchor_key(key) {
            return;
        }
        // The whole key first (item 5366, `docs/CLIENT_INPUT.md` §70): the
        // original's entries that do nothing in a retail game take their
        // key before any arm below reads the logical key without its
        // modifiers (ctrl alt P is entry 21's, not the pause).
        // The acting arms built (item 5369, §71): alt Up and alt Down step
        // the hilite index, Space and shift Space walk the message
        // window's events. A stopped viewer's Space starts it (ours).
        if let Some(vk) = wholekey::virtual_key(key, self.bare_key) {
            match wholekey::action(wholekey::whole(vk, self.input.mods)) {
                // Option −1's two (item 5472, §106): the console under
                // ours' `cheat_keys`, nothing at 0, the retail default.
                wholekey::Action::Nothing(e) if wholekey::CONSOLE.contains(&e) => {
                    if self.args.cheat_keys {
                        self.input(input::Event::Console);
                    }
                    return;
                }
                wholekey::Action::Nothing(_) => return,
                wholekey::Action::Hilite { up } => {
                    let selection = self.input.selection.clone();
                    self.input.hilite.step(&selection, up);
                    return;
                }
                wholekey::Action::Event { forward } => {
                    if !self.playing && forward {
                        self.playing = true;
                    } else {
                        self.next_event(forward);
                    }
                    return;
                }
                // The windows (item 5376, §75): ctrl alt S owes the next
                // frame's shot; alt S and alt L are the menu's SAVE GAME
                // and LOAD GAME; a screen v1 cuts takes its key and does
                // nothing.
                wholekey::Action::Screenshot => {
                    self.shot_owed = !self.shot_owed;
                    return;
                }
                wholekey::Action::Save => {
                    if let Err(e) = self.save_game() {
                        eprintln!("save: {e}");
                    }
                    return;
                }
                wholekey::Action::Load => {
                    if let Err(e) = self.load_game() {
                        eprintln!("load: {e}");
                    }
                    return;
                }
                wholekey::Action::Cut(_) => return,
                // The default arm (item 5397, §76.6): the feedback sound,
                // then `Options::exec` with option −1, which clears the
                // armed spot and placement and mints nothing.
                wholekey::Action::Default(_) => {
                    self.input.exec_no_option();
                    self.play_feedback();
                    return;
                }
                // The help keys (item 5400, §80): the default arm's
                // feedback, then `Options::exec` with option 126: its
                // common block clears the armed spot and placement, and
                // its arm sets the help's level and plays the preference
                // sound. No order.
                wholekey::Action::Help { option, object, .. } => {
                    self.input.exec_no_option();
                    self.play_feedback();
                    self.verbosity = wholekey::help_level(self.verbosity, option, object);
                    self.play_pref_change();
                    return;
                }
                // `OPTION_FORWARD2` and `OPTION_DOWN` (item 5411, §80.6):
                // the default arm's feedback, then the selection's step.
                // Ctrl Up is kind −3 (item 5427, §84.1): on a building or
                // on nothing `lookup` finds no entry, and the press does
                // nothing at all, the armed pick kept.
                wholekey::Action::Advance { back, kind } => {
                    if kind == wholekey::UNITS && !self.input.units_selected() {
                        return;
                    }
                    self.play_feedback();
                    self.input(input::Event::Advance { back });
                    return;
                }
                // The strip's three (item 5560, §124.5): alt M, R and E.
                wholekey::Action::Strip(area) => return self.toggle_strip(area),
                wholekey::Action::Window => {}
            }
        }
        // The hot keys (items 4270 and 5509, `docs/CLIENT_INPUT.md` §22,
        // §116): `0`..`9` and F1..F8, plain, shift, ctrl and both.
        if self.nation_key(key) || self.hot_key(key) {
            return;
        }
        // A key the map holds no entry for is `exec_keymap(KEYMAP_NONE)`:
        // nothing (items 5526 and 5551, §121). The arms below match a named key or
        // a character, without its modifiers.
        if wholekey::virtual_key(key, self.bare_key)
            .is_some_and(|vk| !self.finds(wholekey::whole(vk, self.input.mods)))
        {
            return;
        }
        // `\` (entry 190, item 5564, §128.1), whole key and all: shift makes
        // the character `|`, and ctrl may make it a control character.
        if wholekey::virtual_key(key, self.bare_key)
            .is_some_and(|vk| wholekey::stops_spell(wholekey::whole(vk, self.input.mods)))
        {
            self.play_feedback();
            return self.input(input::Event::StopSpell);
        }
        if self.ctrl {
            // Ctrl Q is `KEYMAP_OPTION_QUIT` (106, option 88): the
            // original asks (`Popup` 4) before `issue_quit` leaves the
            // game (`Options::exec@007188c0`). Item 5298, P6.
            if let Key::Character(c) = key
                && c.eq_ignore_ascii_case("q")
            {
                self.input.menu = false;
                self.input.quitting = true;
                return;
            }
        }
        // The diplomacy screen (item 5333, `docs/CLIENT_INPUT.md` §54): F9
        // is `KEYMAP_OPTION_DIPLO` (entry 100, option 163), the screen
        // opened or shut; Escape, while it is open, answers no to an open
        // confirmation and else shuts it.
        match key {
            Key::Named(NamedKey::F9) => {
                if self.diplomacy.open {
                    self.diplomacy.close();
                } else {
                    self.diplomacy.open();
                }
                return;
            }
            Key::Named(NamedKey::Escape) if self.diplomacy.open => {
                if self.diplomacy.confirm.is_some() {
                    self.diplomacy.confirm = None;
                } else {
                    self.diplomacy.close();
                }
                return;
            }
            _ => {}
        }
        // The form keys (item 5354, `docs/CLIENT_INPUT.md` §65): alt on a
        // letter, which a platform may hand over composed (alt F as `ƒ`)
        // or as a dead key (alt N); the map's key is the bare one, so the
        // layer takes it before any arm below reads the composed key. Alt Z
        // is a citizen's alarm (393, item 5506, §113.4).
        if self.input.mods.alt
            && !self.input.mods.ctrl
            && let Some(b) = self.bare_key
            && (input::form_row(b, self.input.mods.shift).is_some()
                || input::panel_alt_key(b, self.input.mods.shift))
        {
            return self.input(input::Event::Key(b));
        }
        match key {
            Key::Named(NamedKey::Enter) => self.input(input::Event::Enter),
            // The pause key (item 4252, `docs/CLIENT_INPUT.md` §13): an
            // order, not the viewer's Space. F3 is a hot key (§116.4).
            Key::Named(NamedKey::Pause) => self.input(input::Event::Pause),
            // Escape cancels, or opens the menu (item 4696, §40). Q quits
            // nothing: the original binds it to no quit, only to a
            // selection's entries (`OPTION_INFINITE` on a building, item
            // 4868); its quit is ctrl Q, above (item 5298, P6).
            Key::Named(NamedKey::Escape) => {
                let was = self.input.menu;
                self.input(input::Event::Escape);
                if self.input.menu && !was {
                    self.option_menu();
                }
            }
            // F10 is `KEYMAP_OPTION_MENU` (86, option 89). Ctrl F10 is
            // another entry, the objectives' (88, option 93), not built.
            Key::Named(NamedKey::F10) if !self.input.mods.ctrl => self.option_menu(),
            // P is `KEYMAP_OPTION_PAUSE2` (90): option 153, the Pause key's
            // own `issue_toggle_pause`.
            Key::Character(c) if c.as_str() == "p" => self.input(input::Event::Pause),
            // PageDown and PageUp are `KEYMAP_OPTION_ZOOM_IN` (141) and
            // `_ZOOM_OUT` (142): options 148 and 149, a step of the camera.
            Key::Named(NamedKey::PageDown) => {
                playfeel::CameraFeel::zoom_lines(&mut self.camera, 1.0);
            }
            Key::Named(NamedKey::PageUp) => {
                playfeel::CameraFeel::zoom_lines(&mut self.camera, -1.0);
            }
            // Delete is the keymap's `OPTION_DISBAND` (item 4868).
            Key::Named(NamedKey::Delete) => self.input(input::Event::Key(input::DELETE)),
            // Arrow keys are driven continuously in `RedrawRequested` via `self.feel.arrows`.
            Key::Named(
                NamedKey::ArrowLeft
                | NamedKey::ArrowRight
                | NamedKey::ArrowUp
                | NamedKey::ArrowDown,
            ) => {}
            // `=` and `-` (and the keypad's `+` and `-`) are the original's
            // speed keys, `KEYMAP_OPTION_FASTER`/`_FASTER2` (93, 94) and
            // `_SLOWER`/`_SLOWER2` (91, 92): an order each (item 5299,
            // parked 5298a). The zoom keeps PageDown, PageUp and the wheel.
            Key::Character(c) if c.as_str() == "+" || c.as_str() == "=" => {
                self.input(input::Event::SpeedUp)
            }
            Key::Character(c) if c.as_str() == "-" => self.input(input::Event::SpeedDown),
            // `.`, `'` and `;` with their twins are the unit cycles
            // (items 5298 and 5324, `docs/CLIENT_INPUT.md` §49).
            Key::Character(_) if self.unit_cycle() => {}
            // `/` and `]` with their twins are the general cycles (items
            // 5332 and 5335, `docs/CLIENT_INPUT.md` §53, §55).
            Key::Character(_) if self.general_cycle() => {}
            // `,` with its twins is the military cycle (item 5338,
            // `docs/CLIENT_INPUT.md` §57).
            Key::Character(_) if self.military_cycle() => {}
            // Home is `KEYMAP_OPTION_ALL_CURRENT` (220, option 120):
            // `Options::do_all_current@00721190` selects every one of the
            // player's own on the map of a type the selection holds (item
            // 5299, parked 5298b). The camera does not move. On an empty
            // selection it selects nothing, as the original's (DECISIONS
            // 191 §4, item 5309): the city is C's, `_CYCLE_VILLAGE`.
            Key::Named(NamedKey::Home) => {
                let scene = self.world.runner.scene(Some(self.input.player));
                self.input.selection = playfeel::all_current(
                    &scene,
                    self.input.player,
                    &self.input.selection,
                    self.input.building,
                );
            }
            // The console (item 4283, `docs/CLIENT_INPUT.md` §28) on a `~`
            // with no bare key (the whole key above takes one with it):
            // only under ours' `cheat_keys` (item 5472, §106), and nothing
            // at 0, as the original's `SYSTEM_TOGGLE_DEBUG_CONSOLE`.
            Key::Character(c) if c.as_str() == "~" || c.as_str() == "`" => {
                if self.args.cheat_keys {
                    self.input(input::Event::Console)
                }
            }
            // The building cycles (item 5309, `docs/CLIENT_INPUT.md` §43):
            // `KEYMAP_OPTION_CYCLE_*` win in every selection in the panel's
            // standard mode (§41.1).
            // With a citizen's build page open, the cycles' keys are the
            // page's buildings (mode 1, item 5351, §63): `lookup` walks
            // the page's entries first.
            Key::Character(c)
                if !c
                    .chars()
                    .next()
                    .is_some_and(|k| self.input.page_key(k).is_some())
                    && self.cycle(c.as_str()) => {}
            // With ctrl held, the bare key (item 5347): a ctrl `_UPGRADE`
            // research entry is ctrl on the plain letter's key, and a
            // platform may hand ctrl G over as a control character.
            Key::Character(c) => {
                let k = match self.bare_key {
                    Some(b) if self.input.mods.ctrl => Some(b),
                    _ => c.chars().next(),
                };
                if let Some(k) = k {
                    self.input(input::Event::Key(k));
                }
            }
            _ => {}
        }
    }

    /// **A building cycle's key** (`Options::exec@007188c0`'s options 101,
    /// 116 and 109 into `Options::do_cycle_buildtype@0071f440`): plain or
    /// ctrl, the press's level ([`playfeel::CycleClock`]); shift, every one.
    /// Whether the key was a cycle's.
    fn cycle(&mut self, key: &str) -> bool {
        let mods = self.input.mods;
        let Some(&(_, _, ty)) = key.chars().next().and_then(|k| {
            playfeel::CYCLE_KEYS
                .iter()
                .find(|(c, _, _)| *c == k.to_ascii_lowercase())
        }) else {
            return false;
        };
        // The Senate's ctrl twin is option 101 again, and it has no shift
        // twin (entry 447 is unbound); ctrl and shift together, no entry.
        let senate = ty == 0x1b6;
        let option = match (mods.ctrl, mods.shift) {
            (true, true) => return true,
            (false, true) if senate => return true,
            (false, true) => playfeel::OPTION_CYCLE_ALL,
            (true, false) if !senate => playfeel::OPTION_CYCLE_NOZOOM,
            _ => playfeel::OPTION_CYCLE_BUILDTYPE,
        };
        let mode = if option == playfeel::OPTION_CYCLE_ALL {
            playfeel::CycleMode::Every
        } else {
            let now = self.epoch.elapsed().as_millis() as u64;
            playfeel::CycleMode::of_level(self.cycle_clock.level(now, option, ty))
        };
        let scene = self.world.runner.scene(Some(self.input.player));
        let cycled = if ty == playfeel::UNIVERSITY {
            let sim = self.world.runner.sim();
            Some(playfeel::cycle_university(
                &scene,
                self.input.player,
                &self.input.selection,
                self.input.building,
                mode,
                |id| {
                    sim.building_by_o(id.who, id.o)
                        .map_or(0, |b| sim.university_cycle_weight(b))
                },
            ))
        } else {
            playfeel::cycle_buildtype(
                &scene,
                self.input.player,
                &self.input.selection,
                self.input.building,
                ty,
                mode,
            )
        };
        if let Some((selection, look)) = cycled {
            self.input.selection = selection;
            self.input.building = true;
            self.input.placing = None;
            if let Some((x, y)) = look {
                self.camera.loc_x = x;
                self.camera.loc_y = y;
                if let Some(ext) = self.map_extent() {
                    playfeel::CameraFeel::clamp_to_map(&mut self.camera, ext);
                }
            }
        }
        true
    }

    /// **A unit cycle's key** (item 5324, `docs/CLIENT_INPUT.md` §49):
    /// the bare key `.`, `'` or `;` with the held modifiers, looked up in
    /// [`playfeel::UNIT_CYCLES`] as `KeyMap::lookup` matches the whole
    /// key, and run through `Options::do_cycle_unittype@0071f8a0`'s walk.
    /// A combination the map binds to none does nothing. Whether the key
    /// was one of the three.
    fn unit_cycle(&mut self) -> bool {
        let vk = match self.bare_key {
            Some('.') => 0xbe,
            Some('\'') => 0xde,
            Some(';') => 0xba,
            _ => return false,
        };
        let key = self.map_key(vk);
        let Some(c) = playfeel::UNIT_CYCLES.iter().find(|c| c.key == key).copied() else {
            return true;
        };
        // `get_cycle_level` compares the option and its object, -1 for
        // every unit cycle.
        let now = self.epoch.elapsed().as_millis() as u64;
        let clock = &mut self.cycle_clock;
        let mode = playfeel::unit_cycle_mode(&c, || clock.level(now, c.option, -1));
        let sim = self.world.runner.sim();
        let cycled = playfeel::cycle_unittype(
            sim,
            self.input.player,
            &self.input.selection,
            self.input.building,
            mode,
            |i| sim.unit_cycle_is(i, c.ty as usize),
        );
        self.take_cycled(cycled);
        true
    }

    /// **`SoundGlobal::play(S_FEEDBACK)`** (item 5397, §76.6): the
    /// global sound 0x25, which `soundglobals.xml` keys by the name the
    /// executable gives that slot, `FEEDBACK`
    /// (`dynamic_initializer_for_'sound_global_cat_names'@00410fc0`).
    fn play_feedback(&mut self) {
        #[cfg(test)]
        {
            self.feedback += 1;
        }
        if let Some(a) = &mut self.audio {
            a.play_key(FEEDBACK_SOUND);
        }
    }

    /// **`Options::exec@007188c0` with option 314, 315 or 316** (item 5560,
    /// `docs/CLIENT_INPUT.md` §124.5), as the strip's button and the key's
    /// entry both reach it, their `S_FEEDBACK` first: the area opened or
    /// closed, `S_COLLAPSE_INTERFACE`, and the block every option runs,
    /// which clears the armed spot and placement. No order is minted.
    fn toggle_strip(&mut self, area: frame::resources::Area) {
        self.play_feedback();
        self.input.strip = area.toggled(self.input.strip);
        #[cfg(test)]
        {
            self.collapses += 1;
        }
        if let Some(a) = &mut self.audio {
            a.play_key(COLLAPSE_SOUND);
        }
        self.input.exec_no_option();
    }

    /// **`SoundGlobal::play(S_PREF_CHANGE)`** (item 5400, §80): the global
    /// sound 0x60, `PREF_CHANGE` by the same table.
    fn play_pref_change(&mut self) {
        #[cfg(test)]
        {
            self.pref_changes += 1;
        }
        if let Some(a) = &mut self.audio {
            a.play_key(PREF_CHANGE_SOUND);
        }
    }

    /// **`MessageWin::next_event@007e9190`** (entries 108 and 109, item
    /// 5369, §71): the events the sim told this console, walked; the
    /// camera on the place found (ours: put there, not panned).
    fn next_event(&mut self, forward: bool) {
        let alerts = self.world.runner.sim().observe_alerts(0);
        let events = event_walk::events(&alerts, self.input.player);
        let told = alerts.iter().filter(|a| a.tells(self.input.player)).count();
        self.events.sync(told);
        if let Some((x, y)) = self.events.step(&events, forward) {
            self.camera.loc_x = x as f32;
            self.camera.loc_y = y as f32;
            if let Some(ext) = self.map_extent() {
                playfeel::CameraFeel::clamp_to_map(&mut self.camera, ext);
            }
        }
    }

    /// The map's key for a bare virtual key with the held modifiers:
    /// `0x10000` shift, `0x20000` ctrl, `0x40000` alt, as `KeyMap::lookup`
    /// matches the whole key.
    fn map_key(&self, vk: i32) -> i32 {
        wholekey::whole(vk, self.input.mods)
    }

    /// A cycle's pick: the selection, and the camera on it when the walk
    /// looks; `None` leaves both.
    fn take_cycled(&mut self, cycled: Option<playfeel::Cycled>) {
        if let Some((selection, look)) = cycled {
            self.input.selection = selection;
            self.input.building = false;
            self.input.placing = None;
            if let Some((x, y)) = look {
                self.camera.loc_x = x;
                self.camera.loc_y = y;
                if let Some(ext) = self.map_extent() {
                    playfeel::CameraFeel::clamp_to_map(&mut self.camera, ext);
                }
            }
        }
    }

    /// **A general cycle's key** (items 5332 and 5335,
    /// `docs/CLIENT_INPUT.md` §53, §55): the bare key `/` or `]` with the
    /// held modifiers, looked up in [`playfeel::GENERAL_CYCLES`], and run
    /// through `Options::do_cycle_general@00720930`'s walk. A combination
    /// the map binds to none does nothing. Whether the key was one of the
    /// two.
    fn general_cycle(&mut self) -> bool {
        let vk = match self.bare_key {
            Some('/') => 0xbf,
            Some(']') => 0xdd,
            _ => return false,
        };
        let key = self.map_key(vk);
        let Some(c) = playfeel::GENERAL_CYCLES
            .iter()
            .find(|c| c.key == key)
            .copied()
        else {
            return true;
        };
        // `get_cycle_level` compares the option and its object, -1 here.
        let now = self.epoch.elapsed().as_millis() as u64;
        let clock = &mut self.cycle_clock;
        let mode = playfeel::general_cycle_mode(&c, || clock.level(now, c.option, -1));
        let sim = self.world.runner.sim();
        let cycled = playfeel::cycle_general(
            sim,
            self.input.player,
            &self.input.selection,
            self.input.building,
            mode,
            c.patriot,
            |i| sim.unit_cycle_hero(i),
            |i| playfeel::pool_group(sim, i),
        );
        self.take_cycled(cycled);
        true
    }

    /// **A military cycle's key** (item 5338, `docs/CLIENT_INPUT.md`
    /// §57): the bare key `,` with the held modifiers, looked up in
    /// [`playfeel::MILITARY_CYCLES`], and run through
    /// `Options::do_cycle_military@0071fde0`'s walk. A combination the map
    /// binds to none does nothing. Whether the key was `,`.
    fn military_cycle(&mut self) -> bool {
        if self.bare_key != Some(',') {
            return false;
        }
        let key = self.map_key(0xbc);
        let Some(c) = playfeel::MILITARY_CYCLES
            .iter()
            .find(|c| c.key == key)
            .copied()
        else {
            return true;
        };
        // `get_cycle_level` compares the option and its object, -1 here.
        let now = self.epoch.elapsed().as_millis() as u64;
        let clock = &mut self.cycle_clock;
        let mode = playfeel::military_cycle_mode(&c, || clock.level(now, c.option, -1));
        let sim = self.world.runner.sim();
        let player = self.input.player;
        let cycled = playfeel::cycle_military(
            sim,
            player,
            &self.input.selection,
            self.input.building,
            mode,
            |i| playfeel::military_of(sim, i),
            |s| sim.pool_list(player, s),
        );
        self.take_cycled(cycled);
        true
    }

    /// One event through the input layer, under the camera and size the
    /// window draws with: the order it mints is issued to the walk for the
    /// frame about to be stepped, and printed.
    fn input(&mut self, ev: input::Event) {
        #[cfg(test)]
        self.fed.push(ev);
        self.input.chat_screen = self.diplomacy.chat_screen();
        let size = self.size();
        let frame = self.world.runner.frame() as i32;
        // The session's own sight: what the fog hides is no target (item
        // 4202, `docs/CLIENT_INPUT.md` §10).
        let viewer = Some(self.input.player);
        let (scene, terrain) = (self.world.runner.scene(viewer), self.world.runner.terrain());
        // What a press scores each building against (item 5349, §62), and
        // a box tests (item 5352, §64).
        if matches!(ev, input::Event::Press { .. } | input::Event::Drag { .. }) {
            self.input.set_buildings(&self.world.placed_buildings());
        }
        // The HUD first (item 4197): a press on a button is its key; item
        // 4845, a press on the bar's cells is the option each lays.
        let screen = size.unwrap_or((pinned_screen().scaled_xs, pinned_screen().scaled_ys));
        let cells = frame::laid_cells(&self.world, &self.input, screen);
        let view = input::View {
            matrix: self.camera.to_screen_matrix(),
            screen: pinned_screen(),
            size,
            scene: &scene,
            terrain: &terrain,
            sim: Some(self.world.runner.sim()),
            cells: &cells,
            bar: frame::bar_laid(&self.world, self.input.player),
        };
        let is_plain_press = matches!(ev, input::Event::Press { .. })
            && !self.input.mods.shift
            && !self.input.mods.ctrl;
        let double = matches!(ev, input::Event::Press { .. }) && self.double_click.take_left();
        self.input.picked = None;
        // A decided game's one gate (item 5519, `docs/CLIENT_INPUT.md`
        // §113.6): the option's common block runs, and its arm does not.
        if self.decided() && hud::stopped(&self.input, screen, ev, &view) {
            self.input.exec_no_option();
            return;
        }
        let order = match &mut self.recording {
            Some(rec) => match rec.event(&mut self.input, screen, frame, ev, &view) {
                Ok(order) => order,
                Err(e) => {
                    eprintln!("order refused: {e}");
                    return;
                }
            },
            None => hud::event(&mut self.input, screen, frame, ev, &view),
        };
        let now = self.now_ms();
        // The host's double (`docs/CLIENT_INPUT.md` §66): the unit the
        // second press picked, whatever the first was over.
        if order.is_none()
            && is_plain_press
            && double
            && let Some(anchor) = self.input.picked
        {
            {
                let m = self.camera.to_screen_matrix();
                let project = |x: i32, y: i32, z: i32| {
                    let a = render::camera::world_to_screen(
                        &m,
                        &pinned_screen(),
                        x,
                        y,
                        z,
                        Some(screen),
                    );
                    (!a.off_screen).then_some((a.x, a.y))
                };
                let all = playfeel::visible_same_type(
                    anchor,
                    self.input.player,
                    &scene,
                    screen,
                    &project,
                );
                if all.len() > 1 {
                    self.input.selection = all;
                }
            }
        }
        if let Some(order) = order {
            if let Some(ping) = playfeel::ping_for_order(&order, &scene, &terrain, now) {
                self.order_pings.push(ping);
            }
            if let Some(a) = &mut self.audio {
                a.on_order_in(&order, self.world.runner.sim());
            }
            println!("ORDER {order:?}");
            self.world.runner.issue(&order);
            #[cfg(test)]
            self.minted.push(order.clone());
            // A solo game processes its speed commands the turn they are
            // issued, as it does the pause (item 5299): `process_speed_*`
            // clamps the speed and `speed_set` moves the clock's frame
            // time.
            for cmd in &order.2 {
                let speed = match cmd {
                    rondata::commands::Command::SpeedUp => pace::speed_up(self.world.speed),
                    rondata::commands::Command::SpeedDown => pace::speed_down(self.world.speed),
                    _ => continue,
                };
                if speed != self.world.speed {
                    self.world.speed = speed;
                    self.clock.set_speed(speed);
                    println!("SPEED {speed}");
                }
            }
        }
    }

    /// **A press on the diplomacy screen** (item 5333, `docs/CLIENT_INPUT.md`
    /// §54): the line under `(x, y)` of the panel drawn, and its button's
    /// act, with the press's shift and alt; nothing off the panel or with
    /// the screen shut.
    fn diplomacy_press(&mut self, at: (i32, i32)) {
        if !self.diplomacy.open {
            return;
        }
        let Some(size) = self.size() else {
            return;
        };
        let me = self.input.player;
        let frame = self.world.runner.frame() as i32;
        let sim = self.world.runner.sim();
        let drawn = self.diplomacy.drawn(sim, me, &diplomacy::name);
        let labels: Vec<String> = drawn.iter().map(|(l, _)| l.clone()).collect();
        let Some(row) = overlay::line_at(&labels, DIPLOMACY_SCALE, diplomacy::origin(size), at)
        else {
            return;
        };
        let mods = diplomacy::Mods {
            shift: self.input.mods.shift,
            alt: self.input.mods.alt,
        };
        let order = drawn[row]
            .1
            .and_then(|act| self.diplomacy.act(sim, me, frame, act, mods));
        if let Some(order) = order {
            self.issue_minted(order);
        }
    }

    /// An order the window minted outside the input layer, issued as an
    /// input event's is: into the recording's turn, then the runner.
    fn issue_minted(&mut self, order: rondata::recgame::Order) {
        if let Some(rec) = &mut self.recording
            && let Err(e) = rec.order(&order, self.input.paused)
        {
            eprintln!("order refused: {e}");
            return;
        }
        println!("ORDER {order:?}");
        self.world.runner.issue(&order);
        #[cfg(test)]
        self.issued.push(order);
    }

    /// The diplomacy screen's lines as drawn, empty while it is shut.
    fn diplomacy_lines(&self) -> Vec<String> {
        let sim = self.world.runner.sim();
        self.diplomacy
            .drawn(sim, self.input.player, &diplomacy::name)
            .into_iter()
            .map(|(l, _)| l)
            .collect()
    }

    /// Whether pixel `(x, y)` is the minimap's to the mouse: its own corner
    /// on the quad, no half added, as `WorldMap::check_mouse_accept@008c7cb0`
    /// asks it (item 5550, `docs/CLIENT_INPUT.md` §120). The hit alone: the
    /// point an order takes is [`Self::minimap_point`]'s.
    fn on_minimap(&self, (x, y): (i32, i32)) -> bool {
        self.world.minimap.is_some() && self.size().is_some_and(|size| minimap::on_quad(size, x, y))
    }

    /// The world point under pixel `(x, y)` through the minimap's camera,
    /// on the map or off it; `None` with no minimap drawn (item 5557,
    /// `docs/CLIENT_INPUT.md` §127).
    fn minimap_at(&self, (x, y): (i32, i32)) -> Option<(i32, i32)> {
        let back = self.world.minimap.as_ref()?;
        Some(minimap::to_world(self.size()?, back.extent, x, y))
    }

    /// The point an order takes: [`Self::minimap_at`]'s, `None` off the map,
    /// the bound of `WorldMap::on_right_up@008c7050` :65-67.
    fn minimap_point(&self, x: i32, y: i32) -> Option<(i32, i32)> {
        let (w, h) = self.map_extent()?;
        self.minimap_at((x, y))
            .filter(|p| (0..w).contains(&p.0) && (0..h).contains(&p.1))
    }

    /// The camera's look-at to the minimap's point under `at`, held to
    /// `[0, cells · 768]` each way as `update_world_map@008d2ba0` holds it.
    fn minimap_look(&mut self, at: (i32, i32)) {
        let (Some((x, y)), Some((w, h))) = (self.minimap_at(at), self.map_extent()) else {
            return;
        };
        self.camera.loc_x = x.clamp(0, w) as f32;
        self.camera.loc_y = y.clamp(0, h) as f32;
    }

    /// The map's world extent `(width, height)`, when known from the minimap.
    fn map_extent(&self) -> Option<(i32, i32)> {
        self.world.minimap.as_ref().map(|b| b.extent)
    }

    /// A key went down or up (item 5292: the window's and the driver's
    /// one path).
    fn on_key(&mut self, key: &Key, down: bool) {
        // A held arrow pans; the console, the chat line and the page take
        // its press, never its release (`docs/PLAY.md` P5): an arrow let go
        // under them stops.
        let arrow = match key {
            Key::Named(NamedKey::ArrowLeft) => Some(&mut self.feel.arrows.left),
            Key::Named(NamedKey::ArrowRight) => Some(&mut self.feel.arrows.right),
            Key::Named(NamedKey::ArrowUp) => Some(&mut self.feel.arrows.up),
            Key::Named(NamedKey::ArrowDown) => Some(&mut self.feel.arrows.down),
            _ => None,
        };
        if let Some(held) = arrow
            && (!down || (self.page.is_none() && self.input.line.is_none()))
        {
            *held = down;
        }
        if down {
            let stood = self.modal();
            self.key(key);
            self.modal_opened(stood);
        }
    }

    /// **`Window::modal`**: the modal window over the game, the last
    /// opened, which every press, release, move and notch is given ahead
    /// of the holders and the hit test (`get_mouse_window@00a4ede0`; item
    /// 5517, §115.8).
    fn modal(&self) -> Option<Modal> {
        if self.end.open {
            Some(Modal::End)
        } else if self.input.menu {
            Some(Modal::Menu)
        } else if self.input.quitting {
            Some(Modal::Quit)
        } else if self.input.under.is_some() || (self.input.line.is_some() && !self.input.console) {
            Some(Modal::Chat)
        } else if self.diplomacy.open {
            Some(Modal::Diplomacy)
        } else {
            None
        }
    }

    /// The modal window that has the keys: [`Self::modal`], and none for a
    /// key the `~` console hands to the game. `Window::get_key_window
    /// @00a4f5b0` asks the key capture ahead of the modal window, and
    /// `Console::on_key_down@007cc210` asks for no modal window (run, item
    /// 5552, §122.3).
    fn modal_with_keys(&self) -> Option<Modal> {
        self.modal().filter(|_| !self.forwarded)
    }

    /// **A modal window opened since `stood`** (items 5505 and 5517): each
    /// ends its opening with `set_modal`, which drops the mouse's holders
    /// and leaves `dragging`; the menu's alone writes `moving_cam` 0 first
    /// (`MainMenuBase::exec@0059ac80` :24-26, a reading; the diplomacy
    /// screen's and the chat box's leave it, §115.4, §115.8). The middle
    /// button's pan is ours, and stops.
    fn modal_opened(&mut self, stood: Option<Modal>) {
        let now = self.modal();
        if now.is_none() || now == stood {
            return;
        }
        if now == Some(Modal::Menu) {
            self.minimap_held = false;
        }
        self.modal_holds_mouse();
        self.feel.middle_drag = None;
    }

    /// A keypad digit went down or up: 4, 6, 8 and 2 are held as the
    /// arrows are (`Camera::check_scroll@008440f0` reads `keystate[0x64]`,
    /// `[0x66]`, `[0x68]` and `[0x62]` beside them; item 5384), under the
    /// arrows' own rule of who takes a press. The key's state, not its
    /// message: that is the digit's ([`wholekey::folded`]).
    fn hold_pad(&mut self, digit: u8, down: bool) {
        let held = match digit {
            4 => &mut self.feel.keypad.left,
            6 => &mut self.feel.keypad.right,
            8 => &mut self.feel.keypad.up,
            2 => &mut self.feel.keypad.down,
            _ => return,
        };
        if !down || (self.page.is_none() && self.input.line.is_none()) {
            *held = down;
        }
    }

    /// The original's cursor for what the pointer is over (P22): the
    /// right press's dispatch in its preview, [`cursor::chosen`], under
    /// the same view a press is minted with.
    fn show_pointer(&mut self, el: &ActiveEventLoop) {
        let n = self.pointer_number();
        if let Some((window, _, _)) = &self.window {
            self.pointer.show(el, window, &self.args.install, n);
        }
    }

    /// The cursor's number for what the pointer is over ([`cursor::chosen`]
    /// under the view a press is minted with; `Cursors::set`'s number).
    fn pointer_number(&self) -> i32 {
        #[cfg(test)]
        if let Some(n) = self.pointer_poke {
            return n;
        }
        if self.input.selection.is_empty() || self.page.is_some() {
            cursor::MAIN
        } else {
            let size = self.size();
            let viewer = Some(self.input.player);
            let (scene, terrain) = (self.world.runner.scene(viewer), self.world.runner.terrain());
            let view = input::View {
                matrix: self.camera.to_screen_matrix(),
                screen: pinned_screen(),
                size,
                scene: &scene,
                terrain: &terrain,
                sim: Some(self.world.runner.sim()),
                cells: &[],
                bar: false,
            };
            cursor::chosen(&self.input, &view, self.cursor.0, self.cursor.1)
        }
    }

    /// The cursor moved to `at`, in the window's pixels.
    fn on_moved(&mut self, at: (i32, i32)) {
        self.cursor = at;
        self.feel.cursor_inside = true;
        self.input.hover = Some(self.cursor);
        // A move under a modal window is that window's (items 5505, 5517).
        if self.page.is_none() && self.modal().is_none() {
            let tick = frame::left::graphic_tick(self.now_ms());
            // Only the console's own moves measure a stroke (item 5517): its
            // holder's wherever they are, and with none those over it.
            let measures = (self.left_down.is_some() || self.right_down.is_some())
                && self.mouse_window(false, at) == MouseWindow::Console;
            if let Some(right) = self.right_down.as_mut().filter(|_| measures) {
                right.move_right(at);
            }
            // `on_mouse_move@007cef20` measures one `clicking`: the left
            // stroke's while bit 1 stands, under the right threshold when
            // bit 2 does too (§87.3, §95.1 row 31).
            if let Some(left) = &mut self.left_down
                && self.dragging & 1 != 0
                && measures
            {
                left.move_left(at, tick);
            }
        }
        // A move asks `mouse_capture`, then the hit test, which asks the
        // minimap (§115.2); a modal window answers ahead of it.
        if self.page.is_none() && self.held_window(false).is_none() {
            self.map_refuses(self.cursor);
        }
        if self.minimap_held {
            self.minimap_look(self.cursor);
        } else if self.feel.middle_drag.is_some() && self.page.is_none() && self.modal().is_none() {
            let h = self.size().map_or(1080, |(_, h)| h);
            let ext = self.map_extent();
            self.feel
                .middle_moved(&mut self.camera, self.cursor, h, ext);
        }
    }

    /// The present's sim half, at `now` milliseconds: the frames the clock
    /// answers due, the blend, the sound and the camera's own motion;
    /// nothing drawn (item 5292: the driver's tick is the window's).
    fn tick(&mut self, now: u64) {
        // A standing pause steps no frame (`check_new_frame_solo`
        // answers 0 while the bit is set); the orders go on. A
        // playing window steps the frames the clock answers due
        // (item 4696), never one a present.
        let running = self.playing && !self.input.paused && self.page.is_none();
        // Item 4943: the bar's clock under a standing pause, at the
        // wall clock's graphic tick.
        self.world.pause = self.input.paused.then(|| frame::left::graphic_tick(now));
        // Item 4977: the panel's clock, the same wall clock.
        self.world.graphic_tick = frame::left::graphic_tick(now);
        self.input.hilite.tick = self.world.graphic_tick as i32;
        if running && !self.running {
            self.clock.rebase(now);
        }
        self.running = running;
        if running {
            let steps = self.clock.steps(now);
            for k in 0..steps {
                self.session
                    .phase("step", || self.world.step_live(k + 1 == steps));
            }
            self.world.blend = world::Blend::Fraction(self.clock.alpha_mille(now));
            self.keep_on();
        } else {
            self.world.blend = world::Blend::Current;
        }
        let listener = self.listener();
        if let Some(a) = &mut self.audio {
            a.poll_in(
                self.world.runner.sim(),
                self.input.player,
                running,
                listener,
            );
        }
        self.read_reveal();
        if self.page.is_none()
            && self
                .end
                .watch(self.world.runner.sim().game_over(), self.input.prefs.prefs)
        {
            self.end_opened();
        }
        if self.page.is_none()
            && let Some(size) = self.size()
        {
            // What `Camera::check_scroll@008440f0` asks of the keys and
            // never of the edges (item 5384, §77). Ours' line is the
            // capture. The line and the diplomacy screen are each modal:
            // `ChatBox::exec` and `IFaceDiploBase::update_visibility` open
            // theirs with `set_modal(2)`, which counts it (item 5399,
            // §77.8); and the menu, which `MainMenuBase::exec` ends with
            // `set_modal(3)` (item 5408, §77.9); and the end window,
            // which `EndGameWin::exec` ends with `set_modal(2)` (item 5416,
            // §81); and ctrl Q's question, the original's `Popup` 4, which
            // `BasePop::exec` counts with its flags clear of `0x4100`
            // (item 5428, §85). Ours' `~` console line is `ConsoleWin`,
            // which takes the key capture and is never modal
            // (`ConsoleWin::show`; item 5445, reader D's D1).
            self.feel.gate = playfeel::KeyScroll {
                ctrl: self.input.mods.ctrl,
                alt: self.input.mods.alt,
                modal: self.modal().is_some(),
                captured: self.input.line.is_some(),
            };
            // It scrolls at an edge whatever `dragging` is (§95.1 row 34;
            // item 5517): a box drawn to the edge goes on past it, and a
            // stroke whose release a modal window took holds nothing off.
            let allow_edge =
                self.feel.gate.edges() && !self.minimap_held && self.feel.middle_drag.is_none();
            let ext = self.world.minimap.as_ref().map(|b| b.extent);
            // A hot key's pan, a step a drawn frame (§116.3).
            if let Some(to) = self.feel.pan_to
                && hotkeys::pan_step(&mut self.camera, to)
            {
                self.feel.pan_to = None;
            }
            self.feel
                .advance(&mut self.camera, now, self.cursor, size, allow_edge, ext);
        }
    }

    /// A mouse button went down or up at the cursor.
    fn on_mouse(&mut self, button: MouseButton, down: bool) {
        if button == MouseButton::Middle {
            self.middle_held = down;
            if !down {
                self.feel.middle_drag = None;
            }
        }
        let stood = self.modal();
        self.button(button, down);
        self.modal_opened(stood);
    }

    /// [`App::on_mouse`]'s routing: who takes the press or the release.
    fn button(&mut self, button: MouseButton, down: bool) {
        // The host sees every press, whatever takes it (§66.2).
        let host = match button {
            MouseButton::Left => playfeel::HostButton::Left,
            MouseButton::Right => playfeel::HostButton::Right,
            MouseButton::Middle => playfeel::HostButton::Middle,
            MouseButton::Back => playfeel::HostButton::Extra(1),
            MouseButton::Forward => playfeel::HostButton::Extra(2),
            MouseButton::Other(n) => playfeel::HostButton::Extra(n.saturating_add(3)),
        };
        if down {
            let (shift, ctrl) = (self.input.mods.shift, self.input.mods.ctrl);
            let time = self.now_ms() as u32;
            self.double_click.down(host, time, self.cursor, shift, ctrl);
        } else {
            self.double_click.up(host);
        }
        if self.page.is_some() {
            if down {
                match button {
                    MouseButton::Left => self.page_click(self.cursor.1, false),
                    MouseButton::Right => self.page_click(self.cursor.1, true),
                    _ => {}
                }
            }
            return;
        }
        let (x, y) = self.cursor;
        // The release of a press that shut its window is that window's too
        // (`docs/PLAY.md` P4): a button that closes the menu on its press
        // leaves no click for the game under it.
        if !down && button == MouseButton::Left && std::mem::take(&mut self.menu_press) {
            return;
        }
        // A modal window takes every one, writes no holder and ends no
        // stroke begun before it (items 5505 and 5517, §115.4, §115.8).
        if let Some(modal) = self.modal() {
            if modal == Modal::End {
                self.end_mouse(button == MouseButton::Left, down, (x, y));
            } else if button == MouseButton::Left && down {
                self.modal_press(modal, (x, y));
                self.menu_press = self.modal() != Some(modal);
            }
            return;
        }
        // Item 5482 (§107): `Window::get_mouse_window@00a4ede0` names the
        // receiver, and a hit test it runs asks the minimap first.
        if self.held_window(down).is_none() {
            self.map_refuses((x, y));
        }
        let win = self.mouse_window(down, (x, y));
        // Every button's press writes `internal_capture` before the
        // handler (`Window::on_l_button_down@00a54e20` and its siblings,
        // the middle's `00a54cb0` and the extras' `00a549e0`), and every
        // release clears it, whoever's it was (item 5505, §115.3).
        let pressed = self.internal_capture;
        self.internal_capture = down.then_some(win);
        match (button, win, down) {
            (MouseButton::Left, MouseWindow::Minimap, true) => self.map_left_down((x, y)),
            (MouseButton::Left, MouseWindow::Minimap, false) => self.map_left_up(),
            (_, MouseWindow::Button(rect), _) => self.on_button(button, down, rect, pressed),
            // A window of the bar's takes its own and issues nothing.
            (_, MouseWindow::Bar(_), _) => {}
            (MouseButton::Left, _, true) => self.console_down(false),
            (MouseButton::Left, _, false) => self.console_left_up(),
            (MouseButton::Right, MouseWindow::Minimap, true) => self.map_right_down((x, y)),
            (MouseButton::Right, MouseWindow::Minimap, false) => self.map_right_up((x, y)),
            (MouseButton::Right, _, true) => self.console_down(true),
            (MouseButton::Right, _, false) => self.console_right_up(),
            // The pan is ours, on the main view alone.
            (MouseButton::Middle, _, true) => {
                self.feel.middle_drag = (win == MouseWindow::Console).then_some((x, y));
            }
            // A middle release in the window that took its press is a
            // click; the minimap's drops its own capture
            // (`WorldMap::on_middle_click` :32-38).
            (MouseButton::Middle, _, false) => {
                if pressed == Some(win) {
                    if win == MouseWindow::Minimap {
                        self.drop_capture(win);
                    }
                    self.map_click(3);
                }
            }
            // `on_extra_up`: with or without its press.
            (_, _, false) => {
                if let playfeel::HostButton::Extra(n) = host {
                    self.map_click(3 + i32::from(n));
                }
            }
            (_, _, true) => {}
        }
    }

    /// **A button's press or release** (item 5517, §115.9), `rect` its own
    /// and `pressed` the `internal_capture` a release found. A clear one's
    /// left or right press takes `mouse_capture`
    /// (`Button::on_left_down`), and its release clicks it when it is still
    /// the last press's window and the pixel is in it
    /// (`Window::on_l_button_up@00a54d40`): never at the leave. A greyed
    /// one returns ahead of the capture, and `get_mouse_window@00a4ede0`
    /// drops an `internal_capture` that is not enabled.
    fn on_button(
        &mut self,
        button: MouseButton,
        down: bool,
        rect: hud::Rect,
        pressed: Option<MouseWindow>,
    ) {
        let at = self.cursor;
        let win = MouseWindow::Button(rect);
        let clicks = matches!(button, MouseButton::Left | MouseButton::Right);
        if down {
            let over = rect.contains(at.0, at.1);
            if over && self.button_under(at).is_some_and(|b| b.greyed) {
                self.internal_capture = None;
            } else if clicks {
                self.take_capture(win);
            }
            return;
        }
        if !clicks {
            return;
        }
        self.drop_capture(win);
        if pressed != Some(win) || !rect.contains(at.0, at.1) {
            return;
        }
        #[cfg(test)]
        self.button_clicks
            .push(if button == MouseButton::Left { 1 } else { 2 });
        // A right click's own effect is not built (§115.9), nor is a click
        // on those the bar draws and `hud` lays no event for, but for the
        // strip's (item 5560).
        if button != MouseButton::Left {
            return;
        }
        if self.button_under(at).is_some() {
            return self.input(input::Event::Press { x: at.0, y: at.1 });
        }
        let strip = frame::strip_buttons(&self.world, &self.input);
        if let Some((area, _)) = strip.into_iter().find(|b| b.1 == rect) {
            self.toggle_strip(area);
        }
    }

    /// The button `hud` lays at a pixel ([`hud::button_at`]), under the
    /// view [`App::input`] hands a press.
    fn button_under(&self, at: (i32, i32)) -> Option<hud::Under> {
        let size = self.size();
        let screen = size.unwrap_or((pinned_screen().scaled_xs, pinned_screen().scaled_ys));
        let viewer = Some(self.input.player);
        let (scene, terrain) = (self.world.runner.scene(viewer), self.world.runner.terrain());
        let cells = frame::laid_cells(&self.world, &self.input, screen);
        let view = input::View {
            matrix: self.camera.to_screen_matrix(),
            screen: pinned_screen(),
            size,
            scene: &scene,
            terrain: &terrain,
            sim: Some(self.world.runner.sim()),
            cells: &cells,
            bar: frame::bar_laid(&self.world, self.input.player),
        };
        hud::button_at(&self.input, screen, &view, at)
    }

    /// **The hit test** (`Window::get_mouse_window@00a4ede0`'s walk; item
    /// 5517, §115.8): the buttons, which lie over the windows; the
    /// minimap's quad; the bar's windows; and the console, which has what
    /// they leave.
    fn hit_test(&self, at: (i32, i32)) -> MouseWindow {
        if let Some(b) = self.button_under(at) {
            return MouseWindow::Button(b.rect);
        }
        let screen = self
            .size()
            .unwrap_or((pinned_screen().scaled_xs, pinned_screen().scaled_ys));
        let buttons = frame::drawn_buttons(&self.world, &self.input, screen);
        if let Some(r) = buttons.into_iter().find(|r| r.contains(at.0, at.1)) {
            return MouseWindow::Button(r);
        }
        if self.on_minimap(at) {
            return MouseWindow::Minimap;
        }
        frame::bar_windows(&self.world, &self.input, screen)
            .into_iter()
            .find(|(_, r)| r.contains(at.0, at.1))
            .map_or(MouseWindow::Console, |(w, _)| MouseWindow::Bar(w))
    }

    /// A left press on a modal window: its own button under the pixel,
    /// which in ours acts at the press (items 5333 and 4696); the end
    /// window's act at the release ([`Self::end_mouse`]). The question and the chat box have none of ours' to press.
    fn modal_press(&mut self, modal: Modal, (x, y): (i32, i32)) {
        match modal {
            Modal::Menu => self.menu_act((x, y)),
            Modal::Diplomacy => self.diplomacy_press((x, y)),
            Modal::End | Modal::Quit | Modal::Chat => {}
        }
    }

    /// The escape menu's button under `(x, y)`, and what it does.
    fn menu_act(&mut self, (x, y): (i32, i32)) {
        let Some(size) = self.size() else {
            return;
        };
        let Some(action) = playfeel::escape_menu_hit(size, self.input.paused, x, y) else {
            return;
        };
        match action {
            playfeel::MenuAction::Resume => self.input.menu = false,
            playfeel::MenuAction::TogglePause => {
                self.input.menu = false;
                self.input(input::Event::Pause);
            }
            playfeel::MenuAction::Save => {
                self.input.menu = false;
                if let Err(e) = self.save_game() {
                    eprintln!("save: {e}");
                }
            }
            playfeel::MenuAction::Load => {
                self.input.menu = false;
                if let Err(e) = self.load_game() {
                    eprintln!("load: {e}");
                }
            }
            playfeel::MenuAction::Lobby => self.return_to_lobby(),
            playfeel::MenuAction::Quit => self.quit = true,
        }
    }

    /// **`Console::map_click@007c3b30`**, a button's code looked up in the
    /// keymap: 1 and 2, the wheel's, are ours' zoom ([`App::on_wheel`]);
    /// what 3, the middle button's, and the extra buttons' look up is not
    /// built (`docs/CLIENT_INPUT.md` §47.5, §115.7).
    fn map_click(&mut self, code: i32) {
        #[cfg(test)]
        self.map_clicks.push(code);
        let _ = code;
    }

    /// **The wheel over the game** (`OnMouseWheel@005493e0`; item 5505,
    /// §115.5), `lines` notches, above 0 away from the person: the window
    /// `get_mouse_window` names takes it, as it does a release's. A modal
    /// window and the minimap do nothing with it. The console's
    /// (`on_mouse_wheel@007ccfa0`) is the middle click with that button
    /// held, the width under a formation drag, and else the zoom.
    fn on_wheel(&mut self, lines: f32) {
        if self.mouse_window(false, self.cursor) != MouseWindow::Console {
            return;
        }
        if self.middle_held {
            return self.map_click(3);
        }
        if self.dragging_formation().is_none() {
            return playfeel::CameraFeel::zoom_lines(&mut self.camera, lines);
        }
        // `wheel_accum` (:31-47): a turn the other way, or a second's
        // rest, starts it afresh; each whole notch is a step
        // (`mouse_wheel_sensitivity` 1).
        let now = self.now_ms();
        let (stood, last) = self.wheel_accum;
        let goes_on = now.saturating_sub(last) <= 1_000 && stood * lines > 0.0;
        let sum = if goes_on { stood + lines } else { lines };
        let notches = if sum.is_finite() { sum.trunc() } else { 0.0 };
        self.wheel_accum = (sum - notches, now);
        self.input.widen(notches as i32);
    }

    /// The window holding the mouse for a press or a release
    /// (`get_mouse_window@00a4ede0` :29-60): a press asks
    /// `internal_capture`, then `mouse_capture`; a release (and a move)
    /// `mouse_capture` alone. Each holder of ours accepts every pixel
    /// (§107.1 row 12; the console's, run on run1164's packet).
    fn held_window(&self, press: bool) -> Option<MouseWindow> {
        if press {
            self.internal_capture.or(self.mouse_capture)
        } else {
            self.mouse_capture
        }
    }

    /// **The window a press or a release at `(x, y)` reaches** (§107.3):
    /// the open modal window, whose opening dropped both holders (§115.4,
    /// §115.8); else its holder; else [`App::hit_test`]'s.
    fn mouse_window(&self, press: bool, (x, y): (i32, i32)) -> MouseWindow {
        if let Some(modal) = self.modal() {
            return MouseWindow::Modal(modal);
        }
        self.held_window(press)
            .unwrap_or_else(|| self.hit_test((x, y)))
    }

    /// **The hit test asks the minimap's `check_mouse_accept@008c7cb0`**
    /// (run, item 5494, §115.2), which writes `moving_cam` 0 for a pixel
    /// off its quad (:118); the walk reaches it only inside the minimap
    /// window's rect, the quad's bounding box, so a pixel of the main view
    /// leaves the follow standing.
    fn map_refuses(&mut self, (x, y): (i32, i32)) {
        let Some(size) = self.size() else {
            return;
        };
        let quad = minimap::quad(size);
        let inside = |p: i32, corner: fn(&(i32, i32)) -> i32| {
            quad.iter().any(|c| corner(c) <= p) && quad.iter().any(|c| p < corner(c))
        };
        if self.modal().is_none()
            && inside(x, |c| c.0)
            && inside(y, |c| c.1)
            && !self.on_minimap((x, y))
        {
            self.minimap_held = false;
        }
    }

    /// A press's handler takes `mouse_capture` when none stands.
    fn take_capture(&mut self, w: MouseWindow) {
        if self.mouse_capture.is_none() {
            self.mouse_capture = Some(w);
        }
    }

    /// A release's handler drops `mouse_capture` when it is its own.
    fn drop_capture(&mut self, w: MouseWindow) {
        if self.mouse_capture == Some(w) {
            self.mouse_capture = None;
        }
    }

    /// A modal window opened over ours ([`Modal`]):
    /// `Window::set_modal@00a55460` :47-49 drops any other holder, and
    /// the modal window's own presses and releases write
    /// `internal_capture` (§107.1 row 10, a reading).
    fn modal_holds_mouse(&mut self) {
        self.mouse_capture = None;
        self.internal_capture = None;
    }

    /// **`Console::down@007cd8f0`**, the main view's press: it takes the
    /// capture first (:34-37), ahead of the empty selection's return.
    fn console_down(&mut self, right: bool) {
        self.take_capture(MouseWindow::Console);
        if right {
            // Over a counted select group the console's press ORs 2
            // (§95.1 row 5); over an empty one it leaves `dragging` (item
            // 5448, run1164's packet). Under a held left (1 → 3)
            // `clicking` is 1 again, under the right threshold (row 9).
            // `select_x` is written only from 0 (:69-83): under a standing
            // 2, whose release another window took, the anchor stands,
            // and `clicking` is 1 again (:150; item 5482, §107.3).
            let kept = self.right_down.filter(|_| self.dragging & 2 != 0);
            let counted = !self.input.selection.is_empty();
            if counted {
                // `drag_form` off the group, `drag_x` from `dragging` 0
                // (item 5505).
                let (fresh, at) = (self.dragging == 0, self.cursor);
                self.under_view(|input, view| input.right_down(view, at, fresh));
                if self.dragging & 1 != 0
                    && let Some(left) = &mut self.left_down
                {
                    left.rearm_right();
                }
                self.dragging |= 2;
            }
            self.right_down = Some(match kept {
                Some(mut r) => {
                    r.dragged &= !counted;
                    r
                }
                None => input::Stroke::under(
                    self.cursor,
                    frame::left::graphic_tick(self.now_ms()),
                    self.click_drag,
                ),
            });
            return;
        }
        // Item 5418 (§82): a left press on `dragging` 2 cycles the
        // formation and returns, `dragging` kept, or ORs 1 below (item
        // 5455, §95.1 row 6).
        if let Some((dragged, cursor)) = self.dragging_formation() {
            self.input(input::Event::FormPress { dragged, cursor });
            return;
        }
        // From 0 the press's own stroke; from 2 (a press that did not
        // cycle, §87.3) measured from the right press, whose `select_x`
        // stands. Then `dragging |= 1`.
        let held = self.right_down.filter(|_| self.dragging == 2);
        // A 1 still standing, whose release the diplomacy screen took,
        // keeps `select_x` and `drag_stamp`, written only from 0
        // (:69-87); `clicking` is 1 again (item 5505).
        let stands = self.left_down.filter(|_| self.dragging & 1 != 0);
        self.dragging |= 1;
        if let Some(mut left) = stands {
            left.dragged = false;
            self.left_down = Some(left);
            return;
        }
        self.left_down = Some(input::Stroke::left_press(
            self.cursor,
            frame::left::graphic_tick(self.now_ms()),
            self.click_drag,
            held.as_ref(),
        ));
    }

    /// **`Console::on_left_up@007cde90`**: the capture dropped at the head
    /// (:90-102); the selection on the release, a click or a box.
    fn console_left_up(&mut self) {
        self.drop_capture(MouseWindow::Console);
        let (x, y) = self.cursor;
        let stroke = self.left_down.take();
        // `on_left_up` returns on 2 (a press that cycled) and on 0 (the
        // right release cleared it), and writes 0 on every other path
        // (§95.1 rows 19, 21, 24, 27).
        if self.dragging & 1 == 0 {
            return;
        }
        self.dragging = 0;
        let stroke = stroke.unwrap_or_else(|| input::Stroke::new(self.cursor, 0));
        // An armed pick needs the release and press even for one pixel (§38).
        let dragged = stroke.dragged;
        let (sx, sy) = stroke.box_origin();
        self.input(if dragged {
            input::Event::Drag {
                x0: sx,
                y0: sy,
                x1: x,
                y1: y,
            }
        } else if self.input.armed() && self.cursor != stroke.origin {
            let (x0, y0) = stroke.origin;
            input::Event::Drag {
                x0,
                y0,
                x1: x,
                y1: y,
            }
        } else if (sx, sy) == (x, y) {
            input::Event::Press { x, y }
        } else {
            // `left_click@007c3bc0` :141-144: the ray at the cursor, the
            // 2-D point the midpoint with `select_x` (§95.1 row 24).
            input::Event::Click {
                x,
                y,
                px: (sx + x) >> 1,
                py: (sy + y) >> 1,
            }
        });
    }

    /// **`Console::on_right_up@007cd3c0`**: the capture dropped at the
    /// head (:41-52); it issues only from 2 and writes 0 on every path
    /// (§95.1 rows 14, 18): a left stroke still held then loses its
    /// release (`on_left_up` on 0).
    fn console_right_up(&mut self) {
        self.drop_capture(MouseWindow::Console);
        let (x, y) = self.cursor;
        let stroke = self
            .right_down
            .take()
            .unwrap_or_else(|| input::Stroke::new(self.cursor, 0));
        let (x0, y0) = stroke.origin;
        // Nor once the game is decided (`semaphore[0] & 0x40`; item 5505,
        // §115.4).
        let issues = self.dragging == 2 && !self.decided();
        self.dragging = 0;
        self.left_down = None;
        if !issues {
            self.input.right_spent();
            return;
        }
        self.input(if stroke.dragged {
            input::Event::RightDrag {
                x0,
                y0,
                x1: x,
                y1: y,
            }
        } else {
            input::Event::RightPress { x, y }
        });
    }

    /// **The display reveal, read live** (item 5526, `docs/CLIENT_INPUT.md`
    /// §119.5): `semaphore[0] & 0x42`, the start's reveal (no fog drawn) or
    /// the decided game, and whether the seat is out. The simulation writes
    /// both, so the window reads them ahead of each event and present.
    fn read_reveal(&mut self) {
        let beaten = &self.world.runner.sim().leaders.defeated;
        self.input.out = beaten.get(usize::from(self.input.play)).is_some_and(|&b| b);
        self.input.reveal = self.world.fog.is_none() || self.decided();
    }

    /// `Game::semaphore[0] & 0x40`: `Game::check_victory@005926b0` has
    /// decided the game.
    fn decided(&self) -> bool {
        self.world.runner.sim().leaders.victory_checked
    }

    /// **`WorldMap::on_left_down@008c79b0`** :54-60: `moving_cam` 1, the
    /// capture taken when none stands, the camera to the press's point
    /// at once (item 4581; `update_world_map@008d2ba0` follows it).
    fn map_left_down(&mut self, at: (i32, i32)) {
        self.minimap_held = true;
        self.take_capture(MouseWindow::Minimap);
        self.minimap_look(at);
    }

    /// **`WorldMap::on_left_up@008c7b40`** :18-29: under `moving_cam`, 0
    /// and the capture dropped.
    fn map_left_up(&mut self) {
        if std::mem::take(&mut self.minimap_held) {
            self.drop_capture(MouseWindow::Minimap);
        }
    }

    /// **`WorldMap::on_right_down@008c7000`**: the capture taken when none
    /// stands, the press's pixel kept as `down_x`/`down_y`.
    fn map_right_down(&mut self, at: (i32, i32)) {
        self.take_capture(MouseWindow::Minimap);
        self.map_down = Some(at);
    }

    /// **`WorldMap::on_right_up@008c7050`**: the capture dropped, then the
    /// order at the release's map point, none off the map (item 5413,
    /// §77.10); the trader's search at the press's, `down_x`/`down_y`,
    /// which is its last right press wherever the pointer was, and which
    /// no bound holds to the map (item 5557, §127). None yet searches at
    /// −1/−1 (ours, §107.4).
    /// Nothing once the game is decided: it asks `can_activate` (item
    /// 5505, §115.4).
    fn map_right_up(&mut self, (x, y): (i32, i32)) {
        self.drop_capture(MouseWindow::Minimap);
        if self.decided() {
            return;
        }
        let Some((mx, my)) = self.minimap_point(x, y) else {
            return;
        };
        let (x0, y0) = self
            .map_down
            .and_then(|at| self.minimap_at(at))
            .unwrap_or((-1, -1));
        self.input(input::Event::MapRightPress {
            x0,
            y0,
            x: mx,
            y: my,
        });
    }
}

impl ApplicationHandler for App {
    /// The loop's last word, on every way out of the window: its close
    /// button, the keys that quit, and the system's Quit (Cmd Q, a logout),
    /// after which `run_app` never returns (item 5500, §114).
    fn exiting(&mut self, _: &ActiveEventLoop) {
        let _ = self.close_recording();
    }

    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attrs = Window::default_attributes()
            .with_title(if self.page.is_some() {
                "attrition — the lobby"
            } else {
                "attrition — first pixels"
            })
            .with_inner_size(winit::dpi::PhysicalSize::new(
                self.args.size.0,
                self.args.size.1,
            ));
        let window = match el.create_window(attrs) {
            Ok(w) => Arc::new(w),
            Err(e) => {
                eprintln!("client: no window: {e}");
                el.exit();
                return;
            }
        };
        let made = self.session.phase("surface and device", || {
            let surface = self
                .instance
                .create_surface(window.clone())
                .map_err(|e| e.to_string())?;
            let gpu = gpu::Gpu::new(
                &self.instance,
                Some(&surface),
                wgpu::TextureFormat::Bgra8Unorm,
            )?;
            Ok::<_, String>((surface, gpu))
        });
        match made {
            Ok((surface, gpu)) => {
                let s = window.inner_size();
                lay_minimap(&mut self.world, &gpu);
                self.configure(&surface, &gpu, (s.width, s.height));
                window.request_redraw();
                self.window = Some((window, surface, gpu));
            }
            Err(e) => {
                eprintln!("client: {e}");
                el.exit();
            }
        }
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        // winit's fields come off its event here, and nothing else is done
        // here: what the client does with an event is [`App::deliver`]'s,
        // the one door a window and a drive share (item 5389, §78).
        let ev = match event {
            WindowEvent::CloseRequested => {
                el.exit();
                return;
            }
            WindowEvent::Resized(s) => Delivered::Resized(s.width, s.height),
            WindowEvent::Focused(focused) => Delivered::Focused(focused),
            WindowEvent::CursorEntered { .. } => Delivered::CursorEntered,
            WindowEvent::CursorLeft { .. } => Delivered::CursorLeft,
            WindowEvent::MouseWheel { delta, .. } => Delivered::Wheel(delta),
            WindowEvent::KeyboardInput { event, .. } => {
                use winit::platform::modifier_supplement::KeyEventExtModifierSupplement;
                let bare = match event.key_without_modifiers() {
                    Key::Character(c) => c.chars().next(),
                    _ => None,
                };
                let pad = pad_digit(event.physical_key);
                let KeyEvent {
                    logical_key, state, ..
                } = event;
                Delivered::Key {
                    key: logical_key,
                    bare,
                    pad,
                    down: state == ElementState::Pressed,
                }
            }
            WindowEvent::ModifiersChanged(m) => Delivered::Modifiers(m.state()),
            WindowEvent::CursorMoved { position, .. } => Delivered::Moved(position.x, position.y),
            WindowEvent::MouseInput { state, button, .. } => {
                Delivered::Mouse(button, state == ElementState::Pressed)
            }
            WindowEvent::RedrawRequested => Delivered::Redraw,
            _ => return,
        };
        let (moved, redraw) = (
            matches!(ev, Delivered::Moved(..)),
            matches!(ev, Delivered::Redraw),
        );
        let t = Instant::now();
        self.deliver(ev);
        if moved {
            self.show_pointer(el);
        }
        if redraw {
            self.present(el, t);
        }
        if self.quit {
            el.exit();
        }
    }
}

/// The keypad's `.` in [`Delivered::Key`]'s `pad`, past its ten digits.
const PAD_POINT: u8 = 10;

/// The keypad's digit of a physical key, whatever NumLock makes of it, or
/// its `.` ([`PAD_POINT`]).
fn pad_digit(key: winit::keyboard::PhysicalKey) -> Option<u8> {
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
enum Delivered {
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
    fn deliver(&mut self, ev: Delivered) {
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

    /// **The frame the window shows**, into `target` or read back: the
    /// page's lines while it is up, else the game under its live overlay
    /// (the marquee, the pings, the tooltip, the menu, the end's banner,
    /// the diplomacy screen). The present's, ctrl alt S's shot's (§75) and
    /// a drive's still's (item 5389, §78): one composition.
    fn compose(
        &mut self,
        gpu: &gpu::Gpu,
        target: Option<&wgpu::TextureView>,
        size: (u32, u32),
        now: u64,
    ) -> Option<Vec<u8>> {
        if let Some(page) = &self.page {
            return draw_page(gpu, target, page, size);
        }
        // The minimap's press starts no stroke, and its follow may stand
        // under one of the main view's (item 5505, §115.2).
        let marquee = playfeel::Marquee::active(self.left_down, self.cursor);
        let diplomacy = self.diplomacy_lines();
        let live = LiveOverlay {
            marquee,
            pings: &mut self.order_pings,
            now_ms: now,
            diplomacy,
            verbosity: self.verbosity,
            end: self.end.open,
        };
        draw(
            &self.session,
            gpu,
            &mut self.world,
            target,
            &self.camera,
            size,
            self.last_ms,
            Some(&self.input),
            Some(live),
        )
    }

    /// The present's drawn half, on the window's surface; `t` is when its
    /// event arrived, the frame span's start.
    fn present(&mut self, el: &ActiveEventLoop, t: Instant) {
        let now = self.now_ms();
        let Some((window, surface, gpu)) = self.window.take() else {
            return;
        };
        let s = window.inner_size();
        let texture = match surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t)
            | wgpu::CurrentSurfaceTexture::Suboptimal(t) => Some(t),
            _ => None,
        };
        if let Some(texture) = texture {
            let view = texture.texture.create_view(&Default::default());
            let size = (s.width, s.height);
            self.compose(&gpu, Some(&view), size, now);
            // Ctrl alt S's shot (item 5376, §75): the frame drawn again
            // off-screen and written, the flag toggled back.
            if self.shot_owed && self.page.is_none() {
                self.shot_owed = false;
                match self
                    .compose(&gpu, None, size, now)
                    .map(|p| write_screenshot(&self.args.screenshots, &p, size))
                {
                    Some(Ok(path)) => println!("SCREENSHOT {}", path.display()),
                    Some(Err(e)) => eprintln!("screenshot: {e}"),
                    None => {}
                }
            }
            gpu.queue.present(texture);
            self.presented += 1;
            if self.presented == 1 {
                self.session.mark("first pixels");
            }
        }
        self.session.span("frame", t);
        self.last_ms = t.elapsed().as_secs_f64() * 1000.0;
        if self.args.frames.is_some_and(|n| self.presented >= n) {
            el.exit();
        }
        window.request_redraw();
        self.window = Some((window, surface, gpu));
    }
}

fn main() {
    let session = Session::start();
    // **No argument is the app's start** (item 5463, `app`): the install
    // found or asked for, and the window opened on the lobby page.
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let app_start = app::is_app_start(&argv);
    let parsed = if app_start {
        app::args(&app::home())
    } else {
        parse_from(argv)
    };
    let mut args = match parsed {
        Ok(a) => a,
        Err(e) if app_start => {
            app::alert(&e);
            std::process::exit(1);
        }
        Err(e) => {
            eprintln!("client: {e}");
            std::process::exit(64);
        }
    };
    // The lobby page (item 4184): a window under `--lobby` opens on it.
    // A drive (item 5389) is a window's session with no window: the page
    // is shown, and the game starts from it.
    let windowed = args.still.is_none() && !args.headless && args.silhouette.is_none();
    if windowed && args.drive.is_none() && args.kept.is_none() {
        args.kept = Some(kept::beside(&args.saves));
    }
    // `--page-of` (item 4215): the page set to a capture's lobby by its keys.
    let shown = windowed || args.page_still.is_some();
    let made = if args.page_of.is_some() || (args.lobby && shown) {
        let roster = rondata::lobby::Roster::read(&args.install);
        let made = match &args.page_of {
            Some(name) => roster.and_then(|r| {
                let mut page = lobby::Page::of_capture(&args.logs.join(name), r)?;
                for &(setting, value) in &args.sets {
                    page.press(&rondata::lobby::Event::Set { setting, value })?;
                }
                for &tribe in &args.seats {
                    let seat = page.choices.seats.len();
                    page.press(&rondata::lobby::Event::AddSeat)?;
                    page.press(&rondata::lobby::Event::Nation { seat, tribe })?;
                }
                for &(seat, tribe) in &args.nations {
                    page.press(&rondata::lobby::Event::Nation { seat, tribe })?;
                }
                for &(seat, team) in &args.teams {
                    page.press(&rondata::lobby::Event::Team { seat, team })?;
                }
                Ok(page)
            }),
            None => roster.and_then(lobby::Page::new),
        };
        match made {
            Ok(p) => Some(p),
            Err(e) => {
                if app_start {
                    app::alert(&format!("the lobby page: {e}"));
                } else {
                    eprintln!("client: the lobby page: {e}");
                }
                std::process::exit(1);
            }
        }
    } else {
        None
    };
    // In a window (or `--page-still`) the page is shown; off-screen a
    // `--page-of` page starts its game at once.
    let (page, off_screen) = if shown {
        (made, None)
    } else {
        (None, made.map(|p| p.choices))
    };
    if let (Some(out), Some(page)) = (&args.page_still, &page) {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let gpu =
            gpu::Gpu::new(&instance, None, wgpu::TextureFormat::Rgba8Unorm).unwrap_or_else(|e| {
                eprintln!("client: {e}");
                std::process::exit(1);
            });
        let rgba = draw_page(&gpu, None, page, args.size).unwrap_or_default();
        std::fs::write(out, gpu::bmp(&rgba, args.size)).unwrap_or_else(|e| {
            eprintln!("client: {}: {e}", out.display());
            std::process::exit(1);
        });
        println!("page: {}", out.display());
        return;
    }
    let from_page = page.as_ref().map(|p| p.choices.clone());
    // Off-screen `--lobby` with no page builds the harness lobby — the
    // minted script's, run53's — from the install alone (item 4780): its
    // choices are the page's opening, and nothing under `--logs` is read.
    let harness = (args.lobby && from_page.is_none() && off_screen.is_none()).then(|| {
        rondata::lobby::Roster::read(&args.install)
            .and_then(|r| rondata::lobby::Choices::harness(&r))
            .unwrap_or_else(|e| {
                eprintln!("client: the harness lobby: {e}");
                std::process::exit(1);
            })
    });
    let game = match from_page
        .as_ref()
        .or(off_screen.as_ref())
        .or(harness.as_ref())
    {
        Some(c) => world::Game::Page(Box::new(c.clone())),
        None => world::Game::Pair,
    };
    // A lobby opens where the original's does (item 4437, `opening`); the
    // pair keeps run1559b's camera, which its photograph was taken at.
    let a_lobby = !matches!(game, world::Game::Pair);
    let opened = session.phase("open the install and the captures", || {
        World::open_game(&args.install, &args.logs, game)
    });
    let mut world = match opened {
        Ok(w) => w,
        Err(e) => {
            eprintln!("client: {e}");
            std::process::exit(1);
        }
    };
    world.pose = args.pose;
    world.addons = args.addons;
    world.addon_ms = args.addon_ms;
    world.sprites = args.sprites;
    world.trees = args.trees;
    world.textured = args.textured;
    world.debug_ground = args.debug_ground;
    world.debug_lines = args.debug_lines;
    world.speed = pace::speed_of(
        from_page
            .as_ref()
            .or(off_screen.as_ref())
            .or(harness.as_ref()),
    );
    world.set_land_light(args.land_light);
    world.set_mountain_light(!args.mountain_flat);
    session.mark("frame zero");
    // **The idle recording** (item 4413, `docs/RECGAME.md` §10.3): `--record
    // --headless --page-of CAPTURE --frame N` records the page's game as the
    // window does when its person starts it and closes it on N untouched:
    // slot 0's opening preferences at frame 0, N ticks, the file closed on
    // N. Nothing is drawn.
    if let (Some(path), Some(choices)) = (&args.record, &off_screen) {
        let input = input::Input {
            roster: world.names.roster.clone(),
            ..input::Input::new(0)
        };
        let leader = input.leader_options(0);
        let rec = recording::Recording::open(path, choices, &args.install, leader.clone())
            .unwrap_or_else(|e| {
                eprintln!("recording: {e}");
                std::process::exit(1);
            });
        world.runner.issue(&(0, 0, vec![leader]));
        let frame = args.frame.max(1);
        session.phase("run to the frame", || world.run_to(frame));
        println!("LOBBY start, at frame {}", world.runner.frame());
        finish(&session, &args.trace);
        if let Err(e) = rec.save(world.runner.frame()) {
            eprintln!("recording: {e}");
            std::process::exit(1);
        }
        return;
    }
    // Read on the start, as `Game::init` reads it, before any frame runs.
    let opening =
        a_lobby.then(|| opening::camera(&world.runner.scene(Some(0)), &world.runner.terrain()));
    if page.is_none() {
        session.phase("run to the frame", || world.run_to(args.frame));
    }
    world.fog = fog_default(a_lobby, args.fog);
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let mut camera = opening.unwrap_or_else(pinned_camera);
    if let Some((x, y)) = args.look {
        (camera.loc_x, camera.loc_y) = (x, y);
    }
    camera.parallel_distance /= args.zoom;
    if let Some(out) = &args.silhouette {
        let path = silhouette::photo_path();
        let photo = std::fs::read(&path)
            .map_err(|e| e.to_string())
            .and_then(|b| render::tga::decode(&b).map_err(|e| e.to_string()))
            .unwrap_or_else(|e| {
                eprintln!("client: {}: {e}", path.display());
                std::process::exit(1);
            });
        let rows = silhouette::score_frame(
            &mut world,
            &camera,
            &photo,
            render::silhouette::Reader::Colour,
        );
        for (f, (who, o, piece, building)) in &rows {
            println!(
                "{who}/{o} piece {piece}{} window ({}, {})..({}, {}) ours {} theirs {} both {} \
                 overlap {:.3}",
                if *building { " building" } else { "" },
                f.window.x0,
                f.window.y0,
                f.window.x1,
                f.window.y1,
                f.ours,
                f.theirs,
                f.both,
                f.overlap()
            );
        }
        let scored: Vec<_> = rows.iter().map(|(f, _)| *f).collect();
        let (k, n) = render::silhouette::score(&scored, &render::silhouette::READING);
        println!("silhouettes {k} of {n} (frame {})", world.runner.frame());
        let rgba = silhouette::explain(&mut world, &camera, &photo, &scored);
        let size = (photo.width as u32, photo.height as u32);
        std::fs::write(out, gpu::bmp(&rgba, size)).unwrap_or_else(|e| {
            eprintln!("client: {}: {e}", out.display());
            std::process::exit(1);
        });
        return;
    }
    // `--paused`: the still under a standing pause (item 4943).
    world.pause = args.paused;
    world.graphic_tick = args.paused.unwrap_or(0);
    // `--select`: the HUD on the still, for the selection named (item 4197).
    let select = (!args.select.is_empty()).then(|| {
        let scene = world.runner.scene(None);
        let mut input = input::Input::new(0);
        input.roster = world.names.roster.clone();
        input.selection = args
            .select
            .iter()
            .map(|&o| sim::observe::ObjId { who: 0, o })
            .collect();
        input.building = scene.buildings.iter().any(|b| b.id == input.selection[0]);
        input
    });
    if let Some(out) = &args.still {
        let gpu = session
            .phase("device", || {
                gpu::Gpu::new(&instance, None, wgpu::TextureFormat::Rgba8Unorm)
            })
            .unwrap_or_else(|e| {
                eprintln!("client: {e}");
                std::process::exit(1);
            });
        if select.is_some() {
            session.phase("minimap", || lay_minimap(&mut world, &gpu));
        }
        let t = Instant::now();
        let rgba = draw(
            &session,
            &gpu,
            &mut world,
            None,
            &camera,
            args.size,
            0.0,
            select.as_ref(),
            None,
        )
        .unwrap_or_default();
        session.span("frame", t);
        session.mark("first pixels");
        std::fs::write(out, gpu::bmp(&rgba, args.size)).unwrap_or_else(|e| {
            eprintln!("client: {}: {e}", out.display());
            std::process::exit(1);
        });
        println!("still: {} (frame {})", out.display(), world.runner.frame());
    } else if args.headless {
        headless(&session, &instance, &mut world, &camera, &args);
    } else if let Some(file) = args.drive.clone() {
        let trace = args.trace.clone();
        let app = App::new(
            session.clone(),
            world,
            args,
            camera,
            instance,
            page,
            from_page,
            None,
        );
        let code = match drive::run_file(app, &file) {
            Ok(n) => {
                println!("drive: {n} stills");
                0
            }
            Err(e) => {
                eprintln!("client: --drive {}: {e}", file.display());
                1
            }
        };
        finish(&session, &trace);
        std::process::exit(code);
    } else {
        let el = EventLoop::new().unwrap_or_else(|e| {
            eprintln!("client: no event loop: {e}");
            std::process::exit(1);
        });
        let audio = audio::AudioEngine::open(&args.install, args.audio);
        let mut app = App::new(
            session.clone(),
            world,
            args,
            camera,
            instance,
            page,
            from_page,
            audio,
        );
        if let Err(e) = el.run_app(&mut app) {
            eprintln!("client: {e}");
            std::process::exit(1);
        }
        // `exiting` has closed the live game; nothing is left when it ran.
        let _ = app.close_recording();
        println!(
            "presented {} frames, at frame {}",
            app.presented,
            app.world.runner.frame()
        );
        finish(&session, &app.args.trace);
        if app.record_failed {
            std::process::exit(1);
        }
        return;
    }
    finish(&session, &args.trace);
}

/// **The headless session** (item 4161): `--frames N` frames drawn
/// off-screen at `--size`, each stepped first when `--play` is on, as the
/// window's are, and each waited on before the next — a window's present
/// is the wait there. The session the clock's ceilings bound.
fn headless(
    session: &Session,
    instance: &wgpu::Instance,
    world: &mut World,
    camera: &render::Camera,
    args: &Args,
) {
    let gpu = session
        .phase("device", || {
            gpu::Gpu::new(instance, None, wgpu::TextureFormat::Bgra8Unorm)
        })
        .unwrap_or_else(|e| {
            eprintln!("client: {e}");
            std::process::exit(1);
        });
    let target = gpu.target(args.size);
    let view = target.create_view(&Default::default());
    let mut last_ms = 0.0;
    let n = args.frames.unwrap_or(1);
    for i in 0..n {
        let t = Instant::now();
        if args.play {
            session.phase("step", || world.runner.step());
        }
        draw(
            session,
            &gpu,
            world,
            Some(&view),
            camera,
            args.size,
            last_ms,
            None,
            None,
        );
        session.phase("wait", || gpu.wait());
        if i == 0 {
            session.mark("first pixels");
        }
        session.span("frame", t);
        last_ms = t.elapsed().as_secs_f64() * 1000.0;
    }
    println!(
        "drew {n} frames off-screen, at frame {}",
        world.runner.frame()
    );
}

fn finish(session: &Session, path: &std::path::Path) {
    match session.finish(path) {
        Ok(()) => println!("trace: {}", path.display()),
        Err(e) => eprintln!("client: trace {}: {e}", path.display()),
    }
}

#[cfg(test)]
mod tests {
    /// **The simulation takes no graphics** (`CLAUDE.md`'s hard constraint;
    /// `docs/RENDERER.md` §4.2): `sim` has no dependencies at all, so
    /// neither `wgpu` nor `winit` nor an async runtime can reach it; and
    /// `render`, the headless core, has none either. The client is the only
    /// crate that holds them.
    #[test]
    fn the_sim_takes_no_graphics() {
        let manifest = |c: &str| {
            std::fs::read_to_string(format!("{}/../{c}/Cargo.toml", env!("CARGO_MANIFEST_DIR")))
                .unwrap()
        };
        let deps = |text: &str| -> Vec<String> {
            let mut on = false;
            let mut out = Vec::new();
            for l in text.lines() {
                let l = l.trim();
                if l.starts_with('[') {
                    on = l == "[dependencies]";
                } else if on && !l.is_empty() && !l.starts_with('#') {
                    out.push(l.split(['=', ' ']).next().unwrap().to_string());
                }
            }
            out
        };
        assert_eq!(
            deps(&manifest("sim")),
            Vec::<String>::new(),
            "sim has no dependencies"
        );
        assert_eq!(
            deps(&manifest("render")),
            Vec::<String>::new(),
            "render is headless"
        );
        let rondata = deps(&manifest("rondata"));
        for g in ["wgpu", "winit", "tokio", "client"] {
            assert!(!rondata.contains(&g.to_string()), "rondata depends on {g}");
        }
        let client = deps(&manifest("client"));
        assert!(client.contains(&"wgpu".to_string()) && client.contains(&"winit".to_string()));
    }

    /// The pinned camera is run1559b's packet's, bit for bit, and a world
    /// point goes through the GPU's arithmetic — the matrix, the divide by
    /// `w`, the viewport — to the pixel the draw list's anchor names.
    #[test]
    fn the_gpu_s_projection_lands_on_the_draw_list_s_anchor() {
        let c = super::pinned_camera();
        assert_eq!(c.loc_y.to_bits(), 0x46f0_c000);
        let m = c.to_screen_matrix().0;
        for (x, y, z) in [(5016, 30360, 565), (3168, 29744, 300), (0, 0, 0)] {
            let v = [x as f32, y as f32, z as f32, 1.0];
            let clip: Vec<f32> = (0..4)
                .map(|col| (0..4).map(|r| v[r] * m[r * 4 + col]).sum())
                .collect();
            let (nx, ny) = (clip[0] / clip[3], clip[1] / clip[3]);
            let (px, py) = ((nx + 1.0) * 1920.0 * 0.5, (1.0 - ny) * 1080.0 * 0.5);
            let a = render::camera::world_to_screen(
                &c.to_screen_matrix(),
                &super::pinned_screen(),
                x,
                y,
                z,
                Some((1920, 1080)),
            );
            assert!(
                (px - a.x as f32).abs() <= 1.0 && (py - a.y as f32).abs() <= 1.0,
                "({x}, {y}, {z}): gpu ({px}, {py}), anchor ({}, {})",
                a.x,
                a.y
            );
        }
        // run1559b's own pixel for its first SUBOBJECT (packet_points.py's
        // `0 0` row): the screen size is `graphsys`'s, as the original's
        // call takes it — an explicit 1920×1080 lands a row higher, at 624.
        let a = render::camera::world_to_screen(
            &c.to_screen_matrix(),
            &super::pinned_screen(),
            5016,
            30360,
            565,
            None,
        );
        assert_eq!((a.x, a.y), (1489, 625));
    }
}
