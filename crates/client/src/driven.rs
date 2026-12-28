//! **The headless driver** (item 5292, `docs/PLAY.md`): the window's own
//! event path with no window. A key, a press, a release, a move and a tick
//! go through `App`'s `on_key`, `on_mouse`, `on_moved` and `tick`, the
//! methods `window_event` calls, so a row of the play list that lives in
//! the event path is reachable from a test. Nothing is drawn: the driver
//! answers the window's size and wall clock itself (`Bare`).
//!
//! The game is the harness lobby's (`Choices::harness`), opened on the page
//! as `--lobby` opens it and started by the page's own keys at frame 1, so
//! a test reads nothing under `--logs`. On a machine with no install every
//! test here prints `skipping:` and passes; where one is named or the gate
//! audits, a missing one is a red ([`install`]).

use super::*;
use winit::keyboard::SmolStr;

/// **The install the driven tests read** (item 5489). `RON_INSTALL` names it,
/// else the checkout's `game/`, else the main checkout's from a worktree
/// under `.claude/worktrees/<name>/`, as `rondata`'s own test kit looks.
/// `None`, with a `skipping:` line, only on a machine that has none and was
/// told of none: a named install that is not there, or none under the gate's
/// fixture audit, is a red. Every driven test returned green on both.
pub(crate) fn install() -> Option<PathBuf> {
    let named = std::env::var_os("RON_INSTALL").map(PathBuf::from);
    let here = env!("CARGO_MANIFEST_DIR");
    let beside = [
        PathBuf::from(format!("{here}/../../game")),
        PathBuf::from(format!("{here}/../../../../../game")),
    ];
    let audited = std::env::var_os("RON_FIXTURE_AUDIT_DIR").is_some();
    let found = install_of(named, &beside, audited).unwrap_or_else(|e| panic!("{e}"));
    if found.is_none() {
        println!("skipping: no install beside the checkout (set RON_INSTALL)");
    }
    found
}

/// [`install`] as a path, for the tests that open it and skip by what does
/// not read (item 5503, parked 5489b): the same refusal, and the checkout's
/// own `game/`, which is not there, on a machine that has none.
pub(crate) fn install_path() -> PathBuf {
    install().unwrap_or_else(|| PathBuf::from("../../game"))
}

/// [`install`]'s rule: the named install or a refusal, else the first of
/// `beside` that holds one, else a refusal under the `audited` run.
fn install_of(
    named: Option<PathBuf>,
    beside: &[PathBuf],
    audited: bool,
) -> Result<Option<PathBuf>, String> {
    let holds = |p: &PathBuf| p.join("data").is_dir();
    if let Some(root) = named {
        return if holds(&root) {
            Ok(Some(root))
        } else {
            Err(format!(
                "RON_INSTALL names {} and no install is there",
                root.display()
            ))
        };
    }
    match beside.iter().find(|p| holds(p)) {
        Some(root) => Ok(Some(root.clone())),
        None if audited => Err("no install under the gate's fixture audit".into()),
        None => Ok(None),
    }
}

/// **A missing install is a red wherever one was promised** (item 5489, the
/// readers' C-4, C10 and D-T-1): the driven tests answered `None` and passed
/// with `RON_INSTALL` naming nothing. Seen red with the named arm falling
/// through to `Ok(None)`, as it stood.
#[test]
fn a_promised_install_that_is_missing_is_refused() {
    let base = std::env::temp_dir().join(format!("driven-install-{}", std::process::id()));
    let (real, gone) = (base.join("real"), base.join("gone"));
    std::fs::create_dir_all(real.join("data")).expect("a directory");
    let beside = [gone.clone(), real.clone()];
    assert!(install_of(Some(gone.clone()), &beside, false).is_err());
    assert_eq!(
        install_of(Some(real.clone()), &[], true),
        Ok(Some(real.clone()))
    );
    assert_eq!(install_of(None, &beside, false), Ok(Some(real.clone())));
    assert!(install_of(None, std::slice::from_ref(&gone), true).is_err());
    assert_eq!(install_of(None, &[gone], false), Ok(None));
    std::fs::remove_dir_all(&base).expect("removed");
}

/// A key by its character, as winit names it.
pub fn ch(c: &str) -> Key {
    Key::Character(SmolStr::new(c))
}

/// A named key.
pub fn named(k: NamedKey) -> Key {
    Key::Named(k)
}

pub struct Driver {
    pub app: App,
}

impl Driver {
    /// The client on the harness lobby's page, as a window under `--lobby`
    /// opens, at the pinned screen's size and a clock at 0 ms.
    pub fn page() -> Option<Driver> {
        Driver::page_with(&[])
    }

    /// [`Driver::page`] with more arguments, as the command line gives them.
    pub fn page_with(extra: &[&str]) -> Option<Driver> {
        let mut argv = vec!["--frame", "1"];
        argv.extend(extra);
        Driver::page_of(&argv)
    }

    /// The page as `client --lobby --no-audio` and `extra` open it, with no
    /// `--frame` of the driver's own (item 5389: the frame a window's Start
    /// opens on when the command line names none).
    pub fn page_of(extra: &[&str]) -> Option<Driver> {
        let root = install()?;
        let mut argv: Vec<String> = [
            "--install",
            root.to_str().expect("a UTF-8 install path"),
            "--lobby",
            "--no-audio",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        argv.extend(extra.iter().map(|s| s.to_string()));
        let args = parse_from(argv).expect("the driver's arguments parse");
        let roster = rondata::lobby::Roster::read(&args.install).expect("the roster");
        let page = lobby::Page::new(roster).expect("the harness page");
        let choices = page.choices.clone();
        let world = World::open_game(
            &args.install,
            &args.logs,
            world::Game::Page(Box::new(choices.clone())),
        )
        .expect("the harness game opens");
        let camera = opening::camera(&world.runner.scene(Some(0)), &world.runner.terrain());
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let mut app = App::new(
            Session::unsampled(),
            world,
            args,
            camera,
            instance,
            Some(page),
            Some(choices),
            None,
        );
        app.bare = Some(Bare {
            size: (1920, 1080),
            ms: 0,
        });
        Some(Driver { app })
    }

    /// The harness game started from its page: Up wraps to Start, Enter.
    pub fn game() -> Option<Driver> {
        let mut d = Driver::page()?;
        d.start();
        Some(d)
    }

    /// [`Driver::game`] under the command line's `extra`: a drive that
    /// types a console line passes `--cheat-keys` (item 5472, §106), as the
    /// console's key answers only under ours' switch.
    pub fn game_with(extra: &[&str]) -> Option<Driver> {
        let mut d = Driver::page_with(extra)?;
        d.start();
        Some(d)
    }

    /// Start from the page: Up to its last row, Enter.
    pub fn start(&mut self) {
        assert!(self.app.page.is_some(), "no page to start from");
        self.key(named(NamedKey::ArrowUp));
        self.key(named(NamedKey::Enter));
        assert!(self.app.page.is_none(), "the page's Start left the page up");
    }

    /// Ctrl and Q, as a modifiers message leaves the two fields the window
    /// keeps of it.
    pub fn ctrl_q(&mut self) {
        (self.app.ctrl, self.app.input.mods.ctrl) = (true, true);
        self.key(ch("q"));
        (self.app.ctrl, self.app.input.mods.ctrl) = (false, false);
    }

    /// A key pressed and let go.
    pub fn key(&mut self, k: Key) {
        self.down(k.clone());
        self.up(k);
    }

    pub fn down(&mut self, k: Key) {
        self.app.on_key(&k, true);
    }

    pub fn up(&mut self, k: Key) {
        self.app.on_key(&k, false);
    }

    pub fn move_to(&mut self, x: i32, y: i32) {
        self.app.on_moved((x, y));
    }

    pub fn press(&mut self, b: MouseButton) {
        self.app.on_mouse(b, true);
    }

    pub fn release(&mut self, b: MouseButton) {
        self.app.on_mouse(b, false);
    }

    /// A button pressed and let go at `(x, y)`.
    pub fn click(&mut self, b: MouseButton, x: i32, y: i32) {
        self.move_to(x, y);
        self.press(b);
        self.release(b);
    }

    /// The wall clock to `ms`, and the present's sim half at it.
    pub fn tick(&mut self, ms: u64) {
        if let Some(b) = &mut self.app.bare {
            b.ms = ms;
        }
        self.app.tick(ms);
    }

    /// The centre of the menu's button for `item`, at the driver's size.
    pub fn menu_button(&self, item: gamemenu::Item) -> (i32, i32) {
        let size = self.app.size().expect("the driver has a size");
        let (_, r) = gamemenu::buttons(size)
            .into_iter()
            .find(|&(i, _)| i == item)
            .expect("the menu has the button");
        (r.x + r.w / 2, r.y + r.h / 2)
    }

    /// The game left for the page by the menu's Quit Game and its yes.
    pub fn quit_game(&mut self) {
        self.open_menu();
        let (x, y) = self.menu_button(gamemenu::Item::Quit);
        self.click(MouseButton::Left, x, y);
        assert!(self.app.input.quitting && self.app.page.is_none());
        self.key(named(NamedKey::Enter));
    }

    /// Open the menu with Escape on an empty selection.
    pub fn open_menu(&mut self) {
        self.app.input.selection.clear();
        self.app.input.building = false;
        self.key(named(NamedKey::Escape));
        assert!(self.app.input.menu, "Escape on no selection opens the menu");
    }
}

/// **A headless driver runs no sampler** (item 5483): the driven harness
/// writes no trace, so its session spawns no `ps` — a driver that has
/// lived 350 ms holds no resident-set reading.
#[test]
fn a_headless_driver_runs_no_sampler() {
    let Some(d) = Driver::page() else {
        return;
    };
    std::thread::sleep(std::time::Duration::from_millis(350));
    assert_eq!(
        d.app.session.rss_samples(),
        0,
        "a headless driver's session sampled the resident set"
    );
}

/// **The driver drives**: the page starts a game by its keys, a tick at
/// the lobby's speed steps it, Escape opens the menu, its Quit Game asks and
/// the yes opens the page, whose Escape closes the window; all with none.
#[test]
fn the_driver_starts_steps_and_quits() {
    let Some(mut d) = Driver::game() else {
        return;
    };
    assert!(d.app.playing && !d.app.quit);
    let f0 = d.app.world.runner.frame();
    d.tick(0);
    d.tick(2_000);
    assert!(
        d.app.world.runner.frame() > f0,
        "two seconds of ticks stepped no frame (at {f0})"
    );
    d.quit_game();
    assert!(
        d.app.page.is_some() && !d.app.playing && !d.app.quit,
        "the menu's Quit Game, answered yes, is the page"
    );
    d.key(named(NamedKey::Escape));
    assert!(d.app.quit, "the page's Escape closes the window");
}

/// **P5**: an arrow let go under the console stops the pan. Right held, `~`
/// opens the console's line, Right let go: the camera no longer pans.
#[test]
fn an_arrow_let_go_under_the_console_stops() {
    let Some(mut d) = Driver::game_with(&["--cheat-keys"]) else {
        return;
    };
    d.down(named(NamedKey::ArrowRight));
    assert!(d.app.feel.arrows.right);
    d.key(ch("~"));
    assert!(d.app.input.line.is_some(), "`~` opens the console's line");
    d.up(named(NamedKey::ArrowRight));
    assert!(
        !d.app.feel.arrows.right,
        "Right let go under the console still pans"
    );
    // The same under the page: held in the game, let go on the page.
    let Some(mut d) = Driver::game() else {
        return;
    };
    d.down(named(NamedKey::ArrowLeft));
    d.app.page =
        Some(lobby::Page::new(rondata::lobby::Roster::read(&d.app.args.install).unwrap()).unwrap());
    d.up(named(NamedKey::ArrowLeft));
    assert!(
        !d.app.feel.arrows.left,
        "Left let go on the page still pans"
    );
}

/// **P4**: a press on a button of the menu leaves no click, no drag and no
/// box behind it. Return to Game closes the menu on the press; its release reaches
/// no layer as a press, leaves no marquee's anchor, and a middle button
/// let go under the menu leaves no drag that pans the camera after.
#[test]
fn a_menu_press_leaves_nothing_behind() {
    let Some(mut d) = Driver::game() else {
        return;
    };
    // A middle drag begun in the game, its release under the menu.
    d.move_to(500, 500);
    d.press(MouseButton::Middle);
    d.open_menu();
    d.release(MouseButton::Middle);
    let fed = d.app.fed.len();
    let (x, y) = d.menu_button(gamemenu::Item::Return);
    d.move_to(x, y);
    d.press(MouseButton::Left);
    assert!(
        !d.app.input.menu,
        "Return to Game closes the menu on the press"
    );
    d.release(MouseButton::Left);
    assert_eq!(
        &d.app.fed[fed..],
        &[],
        "the menu's press reached the game as a click"
    );
    assert_eq!(d.app.left_down, None, "a marquee's anchor stands");
    assert_eq!(
        d.app.feel.middle_drag, None,
        "a middle drag let go under the menu still pans"
    );
    let cam = (d.app.camera.loc_x, d.app.camera.loc_y);
    d.move_to(900, 700);
    assert_eq!(
        (d.app.camera.loc_x, d.app.camera.loc_y),
        cam,
        "a move with no button held panned the camera"
    );
}

/// A recording path no file holds, beside nothing the trace names.
fn fresh_path(tag: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!(
        "attrition-5292-{tag}-{}-{:?}.rcx",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = std::fs::remove_file(&p);
    p
}

/// The game run on from its start: two seconds of ticks.
fn play_a_while(d: &mut Driver) {
    let at = d.app.bare.map_or(0, |b| b.ms);
    d.tick(at + 1);
    d.tick(at + 2_000);
}

/// **P3**: a second game from the menu opens unpaused, with nothing
/// selected. Paused by P, a unit selected, Quit Game and its yes, Start on the
/// same choices: the game is a new one at its first frame, not the old one
/// resumed, its pause is the sim's, and its selection is empty.
#[test]
fn a_second_game_from_the_menu_opens_fresh() {
    let Some(mut d) = Driver::game() else {
        return;
    };
    play_a_while(&mut d);
    let played = d.app.world.runner.frame();
    assert!(played > 1);
    d.key(ch("p"));
    assert!(d.app.input.paused, "P pauses");
    d.open_menu();
    let own = d
        .app
        .world
        .runner
        .scene(Some(0))
        .units
        .iter()
        .find(|u| u.owner == 0)
        .expect("slot 0 has a unit")
        .id;
    d.app.input.selection = vec![own];
    let (x, y) = d.menu_button(gamemenu::Item::Quit);
    d.click(MouseButton::Left, x, y);
    d.key(named(NamedKey::Enter));
    assert!(d.app.page.is_some(), "Quit Game's yes opens the page");
    d.start();
    assert_eq!(
        d.app.world.runner.frame(),
        1,
        "Start on the same choices resumed the old game at {played}"
    );
    assert!(!d.app.input.paused, "the second game opens paused");
    assert!(
        d.app.input.selection.is_empty(),
        "the old game's selection {:?} carried into the new one",
        d.app.input.selection
    );
    play_a_while(&mut d);
    let f = d.app.world.runner.frame();
    assert!(f > 1, "the second game is frozen at {f}");
    // P now pauses both the client and the sim.
    d.key(ch("p"));
    assert!(d.app.input.paused);
    play_a_while(&mut d);
    play_a_while(&mut d);
    let held = d.app.world.runner.frame();
    play_a_while(&mut d);
    assert_eq!(d.app.world.runner.frame(), held, "P left the sim running");
}

/// **P3**: a recording is closed before another is opened. Under
/// `--record`, Quit Game's yes saves the first game's file, and the second
/// game's Start opens no recording onto it.
#[test]
fn a_recording_is_closed_at_the_lobby() {
    let path = fresh_path("lobby");
    let Some(mut d) = Driver::page_with(&["--record", path.to_str().unwrap()]) else {
        return;
    };
    d.start();
    assert!(d.app.recording.is_some(), "Start under --record records");
    play_a_while(&mut d);
    d.key(ch("p"));
    d.quit_game();
    assert!(
        d.app.recording.is_none() && path.exists(),
        "Quit Game left the recording open, unsaved (page up {}, menu {}, recording live {}, \
         file {} exists {})",
        d.app.page.is_some(),
        d.app.input.menu,
        d.app.recording.is_some(),
        path.display(),
        path.exists()
    );
    let saved = std::fs::read(&path).unwrap();
    d.start();
    // Every game is recorded for the menu's save (item 5318); the second
    // one's recording names no file.
    assert!(
        d.app.recording.as_ref().is_none_or(|r| r.file().is_none()),
        "the second game opened a recording onto a file"
    );
    assert_eq!(
        std::fs::read(&path).unwrap(),
        saved,
        "the first game's file changed"
    );
    let _ = std::fs::remove_file(&path);
}

/// **P2**: a double click takes the visible units of one type, never more
/// than a selection holds. A unit on the opening screen and three hundred
/// more of its type on its point: the take is [`input::SELECT_CAP`] long
/// and holds the unit.
#[test]
fn a_double_click_takes_no_more_than_a_selection_holds() {
    let Some(d) = Driver::game() else {
        return;
    };
    let (id, _) = *pairable(&d).first().expect("two units of one type");
    let mut scene = d.app.world.runner.scene(Some(0));
    let of = |u: &&sim::observe::UnitScene| u.id == id;
    let u = scene.units.iter().find(of).expect("the unit").clone();
    for k in 0..300 {
        let mut c = u.clone();
        c.id.o = 10_000 + k;
        c.captain = c.id.o;
        scene.units.push(c);
    }
    let view = input::View {
        matrix: d.app.camera.to_screen_matrix(),
        screen: pinned_screen(),
        size: d.app.size(),
        scene: &scene,
        terrain: &d.app.world.runner.terrain(),
        sim: Some(d.app.world.runner.sim()),
        cells: &[],
        bar: false,
    };
    let all = view.joined_type(&[], id, false, d.app.input.eyes());
    assert!(all.contains(&id), "the unit picked is taken");
    assert_eq!(all.len(), input::SELECT_CAP, "of 301");
}

/// Slot 0's units on the opening screen with another of their type on it
/// too, each with the pixel a press selects it at (its own pick, never a
/// neighbour's): the double click's material.
fn pairable(d: &Driver) -> Vec<(sim::observe::ObjId, (i32, i32))> {
    let scene = d.app.world.runner.scene(Some(0));
    let m = d.app.camera.to_screen_matrix();
    let size = d.app.size().unwrap();
    let px = |x, y, z| {
        let a = render::camera::world_to_screen(&m, &pinned_screen(), x, y, z, Some(size));
        (!a.off_screen).then_some((a.x, a.y))
    };
    let on: Vec<_> = scene
        .units
        .iter()
        .filter(|u| u.owner == 0 && u.health > 0 && u.ty.is_some())
        .filter_map(|u| Some((u, px(u.pos.x, u.pos.y, u.z)?)))
        .filter(|(_, (x, y))| (100..size.0 - 100).contains(x) && (100..size.1 - 300).contains(y))
        .collect();
    on.iter()
        .filter(|(u, _)| on.iter().any(|(v, _)| v.id != u.id && v.ty == u.ty))
        .map(|(u, p)| (u.id, *p))
        .collect()
}

/// One of slot 0's live units, on screen or not: a selection for a right
/// stroke, which starts no drag over an empty one (item 5448,
/// `docs/CLIENT_INPUT.md` §87.3).
fn own_unit(d: &Driver) -> sim::observe::ObjId {
    d.app
        .world
        .runner
        .scene(Some(0))
        .units
        .iter()
        .find(|u| u.owner == 0 && u.health > 0 && u.ty.is_some())
        .expect("slot 0 holds a unit")
        .id
}

/// A pixel `(x, y)` of the opening screen a press selects nothing at.
fn bare_ground(d: &mut Driver) -> (i32, i32) {
    bare_ground_where(d, |_, _| true)
}

/// [`bare_ground`]'s first pixel that `holds`: the first of all is off the
/// map.
fn bare_ground_where(
    d: &mut Driver,
    holds: impl Fn(&mut Driver, (i32, i32)) -> bool,
) -> (i32, i32) {
    for y in (200..700).step_by(37) {
        for x in (200..1700).step_by(41) {
            d.app.input.selection.clear();
            d.click(MouseButton::Left, x, y);
            if d.app.input.selection.is_empty() && holds(d, (x, y)) {
                return (x, y);
            }
        }
    }
    panic!("no bare ground on the opening screen");
}

/// **P10**: two clicks on one unit take its type; a unit, the ground and
/// the unit again select the unit alone.
#[test]
fn a_unit_the_ground_and_a_unit_is_no_double_click() {
    let Some(mut d) = Driver::game() else {
        return;
    };
    let (u, (x, y)) = *pairable(&d)
        .first()
        .expect("the opening screen holds two units of one type");
    let (gx, gy) = bare_ground(&mut d);
    // The control: a true double click on `u` takes more than `u`.
    d.click(MouseButton::Left, x, y);
    assert_eq!(
        d.app.input.selection,
        [u],
        "a press at its pixel selects it"
    );
    d.click(MouseButton::Left, x, y);
    assert!(
        d.app.input.selection.len() > 1,
        "a double click on {u:?} took {:?}",
        d.app.input.selection
    );
    // Apart in time, then unit, ground, unit.
    d.tick(10_000);
    d.click(MouseButton::Left, x, y);
    d.click(MouseButton::Left, gx, gy);
    assert!(d.app.input.selection.is_empty());
    d.click(MouseButton::Left, x, y);
    assert_eq!(
        d.app.input.selection,
        [u],
        "unit, ground, unit was taken as a double click"
    );
}

/// **F16** (`docs/CLIENT_INPUT.md` §66): the window's own path keeps the
/// host's rule, timed press to press. A first press held 300 ms and a
/// second 499 ms after it are a double; 500 ms after, or two pixels
/// across, they are two clicks. Only the window's clock moves between
/// the presses, no frame: a stepped frame walks the opening's citizen off
/// its pixel (§68, [`a_press_follows_the_citizen_off_its_pixel`]).
#[test]
fn a_double_click_is_the_hosts_from_press_to_press() {
    let Some(mut d) = Driver::game() else {
        return;
    };
    let (u, (x, y)) = *pairable(&d)
        .first()
        .expect("the opening screen holds two units of one type");
    let left = MouseButton::Left;
    let mut clock = 0;
    let mut pair = |d: &mut Driver, held: u64, gap: u64, dx: i32| {
        clock += 5_000;
        let at = |d: &mut Driver, ms: u64| d.app.bare.as_mut().expect("bare").ms = ms;
        d.app.input.selection.clear();
        at(d, clock);
        d.move_to(x, y);
        d.press(left);
        at(d, clock + held);
        d.release(left);
        at(d, clock + gap);
        d.move_to(x + dx, y);
        d.press(left);
        d.release(left);
        d.app.input.selection.clone()
    };
    let took = pair(&mut d, 300, 499, 0);
    assert!(took.len() > 1, "499 ms press to press took {took:?}");
    assert_eq!(pair(&mut d, 0, 500, 0), [u], "500 ms is two clicks");
    let took = pair(&mut d, 0, 100, 2);
    assert_eq!(took.len(), 1, "two pixels across is two clicks: {took:?}");
}

/// **A double click through the window, under the keys** (item 5704,
/// `docs/CLIENT_INPUT.md` §66.6): under ctrl it takes the plain double's
/// type, where two single clicks take nothing; under shift the same, by
/// the join; and a second press let go one pixel off is a double still.
#[test]
fn a_double_click_under_the_keys_takes_the_type() {
    use winit::keyboard::ModifiersState;
    let Some(mut d) = Driver::game() else {
        return;
    };
    let (u, (x, y)) = *pairable(&d)
        .first()
        .expect("the opening screen holds two units of one type");
    let left = MouseButton::Left;
    let mut clock = 0;
    let mut twice = |d: &mut Driver, keys: ModifiersState, gap: u64, slip: i32| {
        clock += 5_000;
        d.app.deliver(crate::Delivered::Modifiers(keys));
        d.app.input.selection.clear();
        for (ms, slip) in [(clock, 0), (clock + gap, slip)] {
            d.app.bare.as_mut().expect("bare").ms = ms;
            d.move_to(x, y);
            d.press(left);
            d.move_to(x + slip, y);
            d.release(left);
        }
        d.app
            .deliver(crate::Delivered::Modifiers(ModifiersState::empty()));
        d.app.input.selection.clone()
    };
    let none = ModifiersState::empty();
    let plain = twice(&mut d, none, 100, 0);
    assert!(
        plain.len() > 1 && plain.contains(&u),
        "a plain double took {plain:?}"
    );
    let ctrl = ModifiersState::CONTROL;
    assert_eq!(twice(&mut d, ctrl, 100, 0), plain, "under ctrl");
    assert_eq!(twice(&mut d, ctrl, 500, 0), [], "two clicks under ctrl");
    let shift = ModifiersState::SHIFT;
    assert_eq!(twice(&mut d, shift, 100, 0), plain, "under shift");
    assert_eq!(twice(&mut d, shift, 500, 0), [u], "two clicks under shift");
    assert_eq!(twice(&mut d, none, 100, 1), plain, "let go a pixel off");
}

/// **A quick second click after a Move pick's ground** (item 5714,
/// `docs/CLIENT_INPUT.md` §66.6), through the window: the first gives the
/// order and spends the pick, and the second, a double on nothing, keeps
/// the group; under shift the pick stands and the second orders nothing.
/// 500 ms apart they are two clicks: the group goes, and shift's second
/// orders again.
#[test]
fn a_double_after_a_move_pick_orders_once_and_keeps_the_group() {
    use winit::keyboard::ModifiersState;
    let Some(mut d) = Driver::game() else {
        return;
    };
    let (u, _) = *pairable(&d)
        .first()
        .expect("the opening screen holds two units of one type");
    // Ground a Move pick orders on: the first bare pixel is off the map.
    let (gx, gy) = bare_ground_where(&mut d, |d, (x, y)| {
        d.app.input.take(vec![u], false);
        d.app.input.picking = Some(crate::input::OPTION_MOVE_TO);
        let before = d.app.minted.len();
        // Apart from the search's own click, or this one is a double.
        d.app.bare.as_mut().expect("bare").ms += 1_000;
        d.click(MouseButton::Left, x, y);
        d.app.input.picking = None;
        d.app.minted.len() > before
    });
    let mut clock = 1_000_000;
    let mut twice = |d: &mut Driver, keys: ModifiersState, gap: u64| {
        clock += 5_000;
        d.app.input.take(vec![u], false);
        d.app.input.picking = Some(crate::input::OPTION_MOVE_TO);
        d.app.deliver(crate::Delivered::Modifiers(keys));
        let before = d.app.minted.len();
        for ms in [clock, clock + gap] {
            d.app.bare.as_mut().expect("bare").ms = ms;
            d.click(MouseButton::Left, gx, gy);
        }
        d.app
            .deliver(crate::Delivered::Modifiers(ModifiersState::empty()));
        let armed = d.app.input.picking.take().is_some();
        let orders = d.app.minted.len() - before;
        (orders, armed, d.app.input.selection.len())
    };
    let (none, shift) = (ModifiersState::empty(), ModifiersState::SHIFT);
    assert_eq!(twice(&mut d, none, 100), (1, false, 1), "a double");
    assert_eq!(twice(&mut d, none, 500), (1, false, 0), "two clicks");
    assert_eq!(twice(&mut d, shift, 100), (1, true, 1), "a double, shift");
    assert_eq!(twice(&mut d, shift, 500), (2, true, 1), "two clicks, shift");
}

/// **P10**: two clicks on a button of the panel, one unit selected, take
/// nothing more: the unit stays the selection.
#[test]
fn two_clicks_on_a_button_select_nothing_more() {
    let Some(mut d) = Driver::game() else {
        return;
    };
    let (u, (x, y)) = *pairable(&d)
        .first()
        .expect("the opening screen holds two units of one type");
    d.click(MouseButton::Left, x, y);
    assert_eq!(d.app.input.selection, [u]);
    d.tick(10_000);
    let size = d.app.size().unwrap();
    let cells = frame::laid_cells(&d.app.world, &d.app.input, size);
    // A cell whose press leaves the selection as it was.
    let mut tried = 0;
    for c in &cells {
        let (cx, cy) = (c.rect.x + c.rect.w / 2, c.rect.y + c.rect.h / 2);
        d.app.input.selection = vec![u];
        d.app.input.building = false;
        d.key(named(NamedKey::Escape));
        d.app.input.selection = vec![u];
        d.app.input.menu = false;
        let at = d.app.bare.unwrap().ms + 1_000;
        d.tick(at);
        d.click(MouseButton::Left, cx, cy);
        if d.app.input.selection != [u] {
            continue;
        }
        tried += 1;
        d.click(MouseButton::Left, cx, cy);
        assert!(
            d.app.input.selection.len() <= 1,
            "two clicks on the cell at ({cx}, {cy}) took a double click: {:?}",
            d.app.input.selection
        );
    }
    assert!(tried > 0, "no cell of {} left the selection", cells.len());
}

/// **P6**: Q, and Start on the page, do what the original's bindings do
/// (`docs/CLIENT_INPUT.md` §40.2, item 5298). Start runs the game with no
/// `--play`. Q quits nothing, in play or in the menu: the original binds no
/// quit to it. Ctrl Q (`KEYMAP_OPTION_QUIT`) asks; Escape stays in the game
/// and Enter leaves it for the page. F10 (`_MENU`) opens the menu, and P
/// (`_PAUSE2`) pauses.
#[test]
fn q_and_start_do_what_the_original_s_keys_do() {
    let Some(mut d) = Driver::game() else {
        return;
    };
    assert!(d.app.playing, "Start left the game standing");
    d.app.input.selection.clear();
    d.app.input.building = false;
    d.key(ch("q"));
    assert!(
        !d.app.quit && !d.app.input.quitting,
        "Q quit a game in play"
    );
    d.key(named(NamedKey::F10));
    assert!(d.app.input.menu, "F10 did not open the menu");
    d.key(ch("q"));
    assert!(!d.app.quit, "Q quit from the menu");
    d.key(named(NamedKey::Escape));
    assert!(!d.app.input.menu);
    let far = d.app.camera.parallel_distance;
    d.key(named(NamedKey::PageDown));
    let near = d.app.camera.parallel_distance;
    assert!(near < far, "PageDown did not zoom in: {far} to {near}");
    d.key(named(NamedKey::PageUp));
    assert!(
        d.app.camera.parallel_distance > near,
        "PageUp did not zoom out"
    );
    d.key(ch("p"));
    assert!(d.app.input.paused, "P did not pause");
    d.key(ch("p"));
    assert!(!d.app.input.paused, "P did not resume");
    d.ctrl_q();
    assert!(d.app.input.quitting, "ctrl Q asked nothing");
    d.key(named(NamedKey::Escape));
    assert!(!d.app.input.quitting && d.app.page.is_none() && !d.app.quit);
    d.ctrl_q();
    d.key(named(NamedKey::Enter));
    assert!(
        d.app.page.is_some() && !d.app.playing && !d.app.quit,
        "ctrl Q answered did not leave the game for the page"
    );
}

/// Slot 0's live, typed units on the opening screen, each with the pixel
/// its point projects to, inside the playfield's margins.
fn own_on_screen(d: &Driver) -> Vec<(sim::observe::ObjId, (i32, i32))> {
    let scene = d.app.world.runner.scene(Some(0));
    let m = d.app.camera.to_screen_matrix();
    let size = d.app.size().unwrap();
    scene
        .units
        .iter()
        .filter(|u| u.owner == 0 && u.health > 0 && u.ty.is_some())
        .filter_map(|u| {
            let a = render::camera::world_to_screen(
                &m,
                &pinned_screen(),
                u.pos.x,
                u.pos.y,
                u.z,
                Some(size),
            );
            (!a.off_screen).then_some((u.id, (a.x, a.y)))
        })
        .filter(|(_, (x, y))| (100..size.0 - 100).contains(x) && (100..size.1 - 300).contains(y))
        .collect()
}

/// **P8**: a gather point set on a unit is drawn to the unit. Slot 0's
/// City selected, a right press on one of its own units mints the
/// action-3 point `(o, who)`; once the sim holds it, the rally line ends at
/// the unit and the order's ping stands on the unit, not at the world
/// point `(o, who)`.
#[test]
fn a_gather_point_on_a_unit_is_drawn_to_the_unit() {
    let Some(mut d) = Driver::game() else {
        return;
    };
    let city = d
        .app
        .world
        .runner
        .scene(Some(0))
        .buildings
        .iter()
        .find(|b| b.owner == 0 && b.city)
        .expect("slot 0 has a City")
        .id;
    let mut named = None;
    for (u, (x, y)) in own_on_screen(&d) {
        d.app.input.selection = vec![city];
        d.app.input.building = true;
        let pings = d.app.order_pings.len();
        d.click(MouseButton::Right, x, y);
        if d.app.order_pings.len() > pings {
            let at = d.app.bare.unwrap().ms;
            d.tick(at + 1);
            d.tick(at + 1_000);
            let sim = d.app.world.runner.sim();
            let b = sim.building_by_o(city.who, city.o).unwrap();
            if sim.buildings[b]
                .gather
                .last()
                .is_some_and(|p| p.action == 3 && p.pos.y == i32::from(u.who))
            {
                named = Some((u, d.app.order_pings.len() - 1));
                break;
            }
        }
    }
    let (_, ping) = named.expect("no unit on the opening screen took an action-3 gather point");
    let sim = d.app.world.runner.sim();
    let b = sim.building_by_o(city.who, city.o).unwrap();
    let p = *sim.buildings[b].gather.last().unwrap();
    let target = sim::observe::ObjId {
        who: p.pos.y as u8,
        o: p.pos.x as i16,
    };
    let scene = d.app.world.as_drawn(d.app.world.runner.scene(None));
    let terrain = d.app.world.runner.terrain();
    let unit = scene
        .units
        .iter()
        .find(|u| u.id == target)
        .expect("the point's unit is in the scene");
    let lines = playfeel::rally_lines(&[city], 0, sim, &scene, &terrain);
    assert_eq!(lines.len(), 1, "the selected City draws one rally line");
    assert_eq!(
        lines[0].last().copied().flatten(),
        Some((unit.pos.x, unit.pos.y, unit.z)),
        "the line to the point (o {}, who {}) does not end at its unit {target:?}",
        p.pos.x,
        p.pos.y
    );
    // The ping was taken at the press, on the scene of that frame: on the
    // unit's place then, never the world point `(o, who)`.
    let ping = d.app.order_pings[ping];
    assert!(
        (ping.x, ping.y) != (p.pos.x, p.pos.y),
        "the ping stands at the world point (o, who) = ({}, {})",
        p.pos.x,
        p.pos.y
    );
    let d2 = i64::from(ping.x - unit.pos.x).pow(2) + i64::from(ping.y - unit.pos.y).pow(2);
    assert!(
        d2 <= 1_536 * 1_536,
        "the ping ({}, {}) is not at the unit ({}, {})",
        ping.x,
        ping.y,
        unit.pos.x,
        unit.pos.y
    );
}

/// **P9**: a ring stands on the figure as drawn between ticks. A unit
/// sent across the map, the window's ticks stepped until a present falls
/// between two frames with the unit's figure drawn short of its point:
/// each ring of the selection is centred on the figure `draw_list` draws,
/// not on the frame's own point. The buildings, whose bars and plates
/// stand on them, are drawn at the scene's own points.
#[test]
fn a_ring_stands_on_the_figure_as_drawn() {
    let Some(mut d) = Driver::game() else {
        return;
    };
    let (u, (x, y)) = *own_on_screen(&d)
        .first()
        .expect("a unit of slot 0 on the opening screen");
    d.click(MouseButton::Left, x, y);
    assert_eq!(
        d.app.input.selection,
        [u],
        "a press at its pixel selects it"
    );
    let size = d.app.size().unwrap();
    let (gx, gy) = if x < size.0 / 2 {
        (size.0 - 150, y)
    } else {
        (150, y)
    };
    d.click(MouseButton::Right, gx, gy);
    let mut ms = d.app.bare.unwrap().ms;
    for _ in 0..400 {
        ms += 23;
        d.tick(ms);
        let world::Blend::Fraction(a) = d.app.world.blend else {
            continue;
        };
        if a == 0 || a >= 1000 {
            continue;
        }
        let scene = d.app.world.runner.scene(None);
        let (figures, buildings, _) = d.app.world.draw_list(&d.app.camera, &pinned_screen(), size);
        let mine: Vec<_> = figures
            .iter()
            .filter(|f| (f.who, f.o) == (u.who, u.o))
            .collect();
        let unit = scene.units.iter().find(|v| v.id == u).unwrap();
        let behind = mine
            .iter()
            .zip(&unit.figures)
            .any(|(f, g)| (f.x, f.y) != (g.pos.x, g.pos.y));
        if !behind {
            continue;
        }
        let names = &d.app.world.names;
        let r = names.rings.get(unit.ty.unwrap()).copied().unwrap_or(0);
        assert!(r > 0, "the unit's type draws no ring");
        let rings = hud::rings(&d.app.input, &d.app.world.as_drawn(scene.clone()), names);
        assert_eq!(rings.len(), mine.len(), "one ring a figure");
        for (ring, f) in rings.iter().zip(&mine) {
            // A ring's first point is its centre plus the radius along x.
            assert_eq!(
                ring.points[0],
                (f.x + r, f.y, f.z),
                "at alpha {a}, a ring stands off its figure as drawn at ({}, {}, {})",
                f.x,
                f.y,
                f.z
            );
        }
        assert_eq!(
            buildings,
            d.app.world.placed_buildings(),
            "a building is drawn off the point its bar and plate stand on"
        );
        return;
    }
    panic!("no present in 400 ticks drew the moving unit between two frames");
}

/// **P21, item 5299**: `=` and `-` (and the keypad's `+` and `-`) are the
/// original's speed keys, `KEYMAP_OPTION_FASTER` and `_SLOWER`, and Home is
/// its `_ALL_CURRENT`. A speed key mints a `speed_up` or `speed_down`
/// order whatever the speed, as `TurnControl::issue_speed_up` does; the
/// speed moves as `CommandPackage::process_speed_up` clamps it, never past
/// Fast in a live game, and the clock takes the new frame time. The zoom
/// does not move. Home selects every one of the player's own of the
/// selection's type and leaves the camera where it was. The saved file
/// carries the four orders.
#[test]
fn the_speed_keys_and_home_do_what_the_original_s_do() {
    let path = fresh_path("speed");
    let Some(mut d) = Driver::page_with(&["--record", path.to_str().unwrap()]) else {
        return;
    };
    d.start();
    play_a_while(&mut d);
    assert_eq!(
        d.app.world.speed,
        pace::NORMAL,
        "the page's game is not at Normal"
    );
    let far = d.app.camera.parallel_distance;
    let mut seen = Vec::new();
    for key in ["=", "+", "+", "-"] {
        d.key(ch(key));
        seen.push(d.app.world.speed);
        assert_eq!(
            d.app.clock.target,
            pace::TIMINGS[usize::from(d.app.world.speed)],
            "{key}: the clock kept its frame time"
        );
    }
    assert_eq!(seen, [3, 3, 3, 2], "the speed after = + + -");
    assert_eq!(
        d.app.camera.parallel_distance, far,
        "a speed key moved the zoom"
    );

    let scene = d.app.world.runner.scene(Some(0));
    let citizen = scene
        .units
        .iter()
        .find(|u| u.owner == 0 && u.health > 0 && u.ty == Some(0))
        .map(|u| u.id)
        .expect("slot 0 has a Citizen");
    let mut want: Vec<_> = scene
        .units
        .iter()
        .filter(|u| u.owner == 0 && u.health > 0 && u.ty == Some(0))
        .map(|u| u.id)
        .collect();
    want.sort();
    assert!(want.len() > 1, "one Citizen alone tells Home nothing");
    d.app.input.selection = vec![citizen];
    d.app.input.building = false;
    let (cx, cy) = (d.app.camera.loc_x, d.app.camera.loc_y);
    d.key(named(NamedKey::Home));
    assert_eq!(
        d.app.input.selection, want,
        "Home did not select every Citizen of slot 0"
    );
    assert_eq!(
        (d.app.camera.loc_x, d.app.camera.loc_y),
        (cx, cy),
        "Home moved the camera"
    );
    d.app.input.selection.clear();
    d.key(named(NamedKey::Home));
    assert!(
        d.app.input.selection.is_empty(),
        "Home on no selection selected something"
    );

    d.quit_game();
    let rec = rondata::recgame::read(path.to_str().unwrap()).expect("the saved file reads");
    let names: Vec<&str> = rec
        .packages
        .iter()
        .flat_map(|p| rondata::commands::decode(&p.data).unwrap_or_default())
        .map(|c| c.name())
        .filter(|n| n.starts_with("speed"))
        .collect();
    assert_eq!(
        names,
        ["speed_up", "speed_up", "speed_up", "speed_down"],
        "the file's speed orders"
    );
    let _ = std::fs::remove_file(&path);
}

/// **P25: a game is saved and loaded from the menu** (item 5318,
/// `docs/CLIENT_INPUT.md` §46). The harness game started from its page,
/// one of slot 0's units sent across the ground by a click and a right
/// click, a second of play, then the menu's SAVE GAME; another second, and
/// the menu's LOAD GAME hands the window back on the saved frame with the
/// state it had then: its scene and the items, goods and cities sums.
#[test]
fn a_game_saved_from_the_menu_loads_on_its_frame() {
    let tmp = std::env::temp_dir().join(format!("attrition-5318-driven-{}", std::process::id()));
    let saves = tmp.to_str().expect("a UTF-8 temp path").to_string();
    let Some(mut d) = Driver::page_with(&["--saves", &saves]) else {
        return;
    };
    d.start();
    let state = |d: &Driver| {
        let sim = d.app.world.runner.sim();
        (
            d.app.world.runner.frame(),
            d.app.world.runner.scene(None),
            [
                sim.checksum_items_adler(),
                sim.checksum_goods_adler(),
                sim.checksum_cities_adler(),
            ],
        )
    };
    d.tick(0);
    let (_, (x, y)) = own_on_screen(&d)[0];
    d.click(MouseButton::Left, x, y);
    let pings = d.app.order_pings.len();
    d.click(MouseButton::Right, x + 200, y + 40);
    assert!(
        d.app.order_pings.len() > pings,
        "the right click gave an order"
    );
    d.tick(1_000);
    d.open_menu();
    let (sx, sy) = d.menu_button(gamemenu::Item::Save);
    d.click(MouseButton::Left, sx, sy);
    let saved = state(&d);
    let file = tmp.join("game-0001.rcx");
    assert!(file.is_file(), "SAVE GAME wrote {}", file.display());
    assert!(!d.app.input.menu, "SAVE GAME closes the menu");
    d.tick(2_000);
    assert!(d.app.world.runner.frame() > saved.0, "the game went on");
    d.open_menu();
    let (lx, ly) = d.menu_button(gamemenu::Item::Load);
    d.click(MouseButton::Left, lx, ly);
    let _ = std::fs::remove_dir_all(&tmp);
    assert!(
        d.app.playing && !d.app.input.menu,
        "LOAD GAME hands the window back"
    );
    assert_eq!(
        d.app.world.runner.frame(),
        saved.0,
        "LOAD GAME stands on the saved frame"
    );
    assert!(
        state(&d) == saved,
        "the loaded game is the saved one on its frame"
    );
}

/// A press on the diplomacy screen's line whose button is `act`, at the
/// centre of its text as the panel is drawn (item 5333).
fn press_line(d: &mut Driver, act: diplomacy::Act) {
    let size = d.app.size().expect("the driver has a size");
    let drawn = d.app.diplomacy.drawn(
        d.app.world.runner.sim(),
        d.app.input.player,
        &diplomacy::name,
    );
    let row = drawn
        .iter()
        .position(|(_, a)| *a == Some(act))
        .unwrap_or_else(|| panic!("no line for {act:?}: {drawn:?}"));
    let (x, y) = overlay::line_centre(DIPLOMACY_SCALE, diplomacy::origin(size), row);
    d.click(MouseButton::Left, x, y);
}

/// Ticks of 10 ms until the sim has stepped a frame past `f`.
fn step_past(d: &mut Driver, f: i64) {
    let mut at = d.app.bare.map_or(0, |b| b.ms);
    while d.app.world.runner.frame() <= f {
        at += 10;
        d.tick(at);
        assert!(at < 60_000, "a minute of ticks stepped no frame past {f}");
    }
}

/// **P26: peace and a tribute offered in the window** (item 5333,
/// `docs/CLIENT_INPUT.md` §54): F9 opens the screen, a press on its
/// negotiate line opens one leader's table, and presses on its peace check
/// and on its food give with shift held mint the orders
/// `IFaceDiploNeg::on_check_clicked` and `on_button_clicked` mint (§52.1:
/// treaty 1 when peace is not the ask; 500 with shift, clamped by
/// `LeaderOut::issue_tribute` to the stock less what is on the table),
/// written here from that reading. Issued through the runner, they move
/// the console's leader's record on the next frame stepped.
#[test]
fn a_diplomacy_click_in_the_window_mints_the_handler_s_order() {
    use diplomacy::{Act, Click, Diplomacy, Mods};
    use rondata::commands::Command;
    let Some(mut d) = Driver::game() else {
        return;
    };
    play_a_while(&mut d);
    d.key(named(NamedKey::F9));
    assert!(d.app.diplomacy.open, "F9 opened no diplomacy screen");
    let me = d.app.input.player;
    let whom = *Diplomacy::others(d.app.world.runner.sim(), me)
        .first()
        .expect("the harness game has another leader");
    press_line(&mut d, Act::Negotiate(whom));
    assert_eq!(d.app.diplomacy.whom, Some(whom), "the negotiate line");
    let (m, w) = (me as usize, whom as usize);
    let food = sim::economy::Resource::Food.index();
    let sim = d.app.world.runner.sim();
    let before = sim.leaders.tribute[m].dip[w];
    let stock = sim.economy.ledgers[m].bucket[food];
    let frame = d.app.world.runner.frame();
    press_line(&mut d, Act::Do(whom, Click::Peace));
    d.app.input.mods.shift = true;
    press_line(
        &mut d,
        Act::Do(
            whom,
            Click::Give(sim::economy::Resource::Food, Mods::default()),
        ),
    );
    d.app.input.mods.shift = false;
    let treaty = if before.treaty == 1 { -1 } else { 1 };
    let left = stock - before.offers[food];
    let amount = if left < 0 { 0 } else { left.min(500) };
    let (who, w32) = (i32::from(me), i32::from(whom));
    let ask = Command::Treaty {
        who,
        whom: w32,
        treaty,
    };
    let give = Command::Tribute {
        who,
        whom: w32,
        good: food as i32,
        amount,
    };
    assert_eq!(
        d.app.issued,
        vec![
            (frame as i32, who, vec![ask.clone()]),
            (frame as i32, who, vec![give.clone()]),
        ],
        "the screen's presses minted the handlers' orders"
    );
    assert!(d.app.diplomacy.open, "the presses shut the screen");
    step_past(&mut d, frame);
    let after = &d.app.world.runner.sim().leaders.tribute[m].dip[w];
    assert_eq!(
        (after.treaty, after.offers[food]),
        (treaty, before.offers[food] + amount),
        "the console's record after the frame the orders were issued on \
         (before: treaty {}, food {})",
        before.treaty,
        before.offers[food]
    );
    // The file (§50.4's step 3, its first half): the recording every
    // game keeps takes the two orders into the turn's one package
    // (`recgame::minted_packages`), and the file read back carries them.
    let path = fresh_path("diplomacy");
    let last = d.app.world.runner.frame();
    d.app
        .recording
        .as_ref()
        .expect("every game is recorded")
        .save_to(&path, last)
        .expect("the recording saves");
    let rec = rondata::recgame::read(path.to_str().unwrap()).expect("the file reads back");
    let _ = std::fs::remove_file(&path);
    let carried: Vec<rondata::recgame::Order> = rec
        .packages
        .iter()
        .filter_map(|p| {
            let cmds = rondata::commands::decode(&p.data).ok()?;
            cmds.iter()
                .any(|c| matches!(c, Command::Treaty { .. } | Command::Tribute { .. }))
                .then_some((p.frame, p.play, cmds))
        })
        .collect();
    assert_eq!(
        carried,
        vec![(frame as i32, who, vec![ask, give])],
        "the file carries the screen's orders in their turn"
    );
    // The count (§56): the window mints the negotiated script field for
    // field, the orders the original played in run2523.
    assert_eq!(
        carried,
        rondata::script::negotiated(),
        "the window minted the negotiated script"
    );
    // Escape shuts the screen.
    d.key(named(NamedKey::Escape));
    assert!(!d.app.diplomacy.open && !d.app.input.menu);
}

/// A press of a bare key `c` with `mods` held, as `window_event` hands it:
/// the bare key first (`key_without_modifiers`), then the logical key.
fn press_bare(d: &mut Driver, c: char, mods: input::Mods) {
    d.app.input.mods = mods;
    d.app.bare_key = Some(c);
    d.key(ch(&c.to_string()));
    d.app.bare_key = None;
    d.app.input.mods = input::Mods::default();
}

/// **P21: `/` and `]` run the general cycles in the window** (item 5335,
/// `docs/CLIENT_INPUT.md` §55). The harness game started from its page,
/// two of slot 0's units made a general and a Patriot (the runner's test
/// setter: no early game has a hero), then each of the five entries
/// pressed through the window's own key path: `/` on no selection takes
/// the Patriot first, the camera on it; ctrl `/` from the Patriot is the
/// general, the camera still; `]` from the general is the Patriot; ctrl
/// `]` likewise, the camera still; shift `/` is every hero, from after
/// the leader. A key no entry binds (alt `]`) leaves the selection.
#[test]
fn the_general_cycles_run_in_the_window() {
    let Some(mut d) = Driver::game() else {
        return;
    };
    play_a_while(&mut d);
    // A general and a Patriot among the type table, by the cycle's own
    // two tests on a unit made each in turn.
    let (g, p, p_at) = {
        let sim = d.app.world.runner.sim_mut_for_a_test();
        let mut own: Vec<usize> = (0..sim.units.len())
            .filter(|&i| {
                let u = &sim.units[i];
                u.owner == 0 && u.health > 0 && u.on_map && u.inside.is_none()
            })
            .collect();
        own.sort_by_key(|&i| sim.units[i].index);
        assert!(own.len() >= 2, "slot 0 has two units on the map");
        let (a, b) = (own[0], own[1]);
        let keep = sim.units[a].ty;
        let mut kind = |want: (bool, bool)| {
            (0..sim.tables.unit_types.len()).find(|&t| {
                sim.units[a].ty = Some(t);
                sim.unit_cycle_hero(a) == want
            })
        };
        let general = kind((true, false)).expect("a general's type");
        let patriot = kind((true, true)).expect("a Patriot's type");
        sim.units[a].ty = keep;
        for &i in &own {
            assert!(!sim.unit_cycle_hero(i).0, "a hero on the map at the start");
        }
        sim.units[a].ty = Some(general);
        sim.units[b].ty = Some(patriot);
        let id = |i: usize| sim::observe::ObjId {
            who: 0,
            o: sim.units[i].index,
        };
        let pos = sim.units[b].pos;
        (id(a), id(b), (pos.x as f32, pos.y as f32))
    };
    let plain = input::Mods::default();
    let ctrl = input::Mods {
        ctrl: true,
        ..plain
    };
    let shift = input::Mods {
        shift: true,
        ..plain
    };

    d.app.input.selection.clear();
    d.app.camera.loc_x = 0.0;
    d.app.camera.loc_y = 0.0;
    press_bare(&mut d, '/', plain);
    assert_eq!(
        d.app.input.selection,
        [p],
        "/ on nothing: the Patriot first"
    );
    let camera = (d.app.camera.loc_x, d.app.camera.loc_y);
    if let Some(ext) = d.app.map_extent() {
        let mut want = d.app.camera;
        (want.loc_x, want.loc_y) = p_at;
        playfeel::CameraFeel::clamp_to_map(&mut want, ext);
        assert_eq!(
            camera,
            (want.loc_x, want.loc_y),
            "/: the camera on the Patriot"
        );
    }
    // The level's clock asks the epoch: a second `/` this soon would be
    // level 2; the ctrl twin asks no level.
    press_bare(&mut d, '/', ctrl);
    assert_eq!(d.app.input.selection, [g], "ctrl /: the next hero, any");
    assert_eq!(
        (d.app.camera.loc_x, d.app.camera.loc_y),
        camera,
        "ctrl /: the camera moved"
    );
    press_bare(&mut d, ']', ctrl);
    assert_eq!(d.app.input.selection, [p], "ctrl ]: the Patriot alone");
    // From the Patriot, `]` walks the Patriots alone and wraps to it; `/`
    // would take the general.
    press_bare(&mut d, ']', ctrl);
    assert_eq!(
        d.app.input.selection,
        [p],
        "ctrl ]: the general is no Patriot"
    );
    d.app.input.selection = vec![g];
    d.app.cycle_clock = playfeel::CycleClock::default();
    press_bare(&mut d, ']', plain);
    assert_eq!(
        d.app.input.selection,
        [p],
        "]: the Patriot from the general"
    );
    d.app.input.selection = vec![g];
    press_bare(&mut d, '/', shift);
    assert_eq!(
        d.app.input.selection,
        [p, g],
        "shift /: every hero from after the leader"
    );
    press_bare(&mut d, ']', input::Mods { alt: true, ..plain });
    assert_eq!(d.app.input.selection, [p, g], "alt ]: no entry, no change");
}

/// **P21: `,` runs the military cycle in the window** (item 5338,
/// `docs/CLIENT_INPUT.md` §57). The harness game started from its page;
/// three of slot 0's units made two of an armed land type and a general
/// (the runner's test setter: no early game is armed so), and the second
/// and third sent across the ground together by a right click, which
/// pushes their group through the game's own order path. Then, through
/// the window's key path: `,` from the first takes no unit in a group,
/// so the group whose record does not list it, the camera on its first;
/// ctrl `,` from the group's member skips that group and takes the first;
/// shift `,` is every one from after the leader. `/` on nothing is the
/// general and its group (§57.1, 5332a). Alt `,` binds no entry.
#[test]
fn the_military_cycle_runs_in_the_window() {
    let Some(mut d) = Driver::game() else {
        return;
    };
    play_a_while(&mut d);
    let (a, b, c) = {
        let sim = d.app.world.runner.sim_mut_for_a_test();
        let mut own: Vec<usize> = (0..sim.units.len())
            .filter(|&i| {
                let u = &sim.units[i];
                u.owner == 0 && u.health > 0 && u.on_map && u.inside.is_none() && u.captain
            })
            .collect();
        own.sort_by_key(|&i| sim.units[i].index);
        assert!(own.len() >= 3, "slot 0 has three units on the map");
        for &i in &own {
            assert!(
                !playfeel::military_of(sim, i).counts,
                "a military unit on the map at the start"
            );
            assert!(!sim.unit_cycle_hero(i).0, "a hero on the map at the start");
        }
        let (a, b, c) = (own[0], own[1], own[2]);
        let keep = sim.units[a].ty;
        let mut kind = |want: &dyn Fn(&sim::Sim, usize) -> bool| {
            (0..sim.tables.unit_types.len()).find(|&t| {
                sim.units[a].ty = Some(t);
                want(sim, a)
            })
        };
        let armed = kind(&|sim, i| {
            let m = playfeel::military_of(sim, i);
            m.walks && !m.sea && !sim.unit_cycle_hero(i).0
        })
        .expect("an armed land type");
        let general =
            kind(&|sim, i| sim.unit_cycle_hero(i) == (true, false)).expect("a general's type");
        sim.units[a].ty = keep;
        // The whole type: with `type_index` left a Citizen's, the pair's press
        // on a forest gathers (item 5668).
        for (i, t) in [(a, armed), (b, general), (c, armed)] {
            sim.units[i].ty = Some(t);
            sim.units[i].type_index = rondata::load::BASE_UNITTYPES + t as i32;
        }
        assert!(playfeel::military_of(sim, b).walks, "the general is walked");
        (a, b, c)
    };
    let id = |d: &Driver, i: usize| sim::observe::ObjId {
        who: 0,
        o: d.app.world.runner.sim().units[i].index,
    };
    let (ia, ib, ic) = (id(&d, a), id(&d, b), id(&d, c));
    // The second and third moved as one: the game pushes their group.
    let (_, (x, y)) = own_on_screen(&d)
        .into_iter()
        .find(|(o, _)| *o == ib)
        .expect("the second unit on the screen");
    d.app.input.selection = vec![ib, ic];
    d.app.input.building = false;
    d.click(MouseButton::Right, x + 120, y + 40);
    d.tick(d.app.bare.map_or(0, |b| b.ms) + 200);
    let (s, record) = {
        let sim = d.app.world.runner.sim();
        let s = sim.units[b].group_ptr.expect("the move pushed a group");
        assert_eq!(sim.units[c].group_ptr, Some(s), "one group for both");
        assert_eq!(sim.units[a].group_ptr, None, "the first in no group");
        let record: Vec<sim::observe::ObjId> = sim
            .pool_list(0, s)
            .into_iter()
            .map(|o| sim::observe::ObjId { who: 0, o })
            .collect();
        let mut held = record.clone();
        held.sort_by_key(|x| x.o);
        assert_eq!(held, [ib, ic], "the record lists the two");
        (s, record)
    };
    let at = |d: &Driver, i: usize| {
        let p = d.app.world.runner.sim().units[i].pos;
        (p.x as f32, p.y as f32)
    };
    let plain = input::Mods::default();
    let ctrl = input::Mods {
        ctrl: true,
        ..plain
    };
    let shift = input::Mods {
        shift: true,
        ..plain
    };

    d.app.input.selection = vec![ia];
    d.app.cycle_clock = playfeel::CycleClock::default();
    press_bare(&mut d, ',', plain);
    assert_eq!(
        d.app.input.selection, record,
        ",: no unit after the first outside a group; group {s}"
    );
    if let Some(ext) = d.app.map_extent() {
        let mut want = d.app.camera;
        (want.loc_x, want.loc_y) = at(&d, record_unit(&d, record[0]));
        playfeel::CameraFeel::clamp_to_map(&mut want, ext);
        assert_eq!(
            (d.app.camera.loc_x, d.app.camera.loc_y),
            (want.loc_x, want.loc_y),
            ",: the camera on the group's first"
        );
    }
    let camera = (d.app.camera.loc_x, d.app.camera.loc_y);
    d.app.input.selection = vec![ic];
    press_bare(&mut d, ',', ctrl);
    assert_eq!(
        d.app.input.selection,
        [ia],
        "ctrl ,: the leader's group skipped, the first in no group"
    );
    assert_eq!(
        (d.app.camera.loc_x, d.app.camera.loc_y),
        camera,
        "ctrl ,: the camera moved"
    );
    press_bare(&mut d, ',', shift);
    assert_eq!(
        d.app.input.selection,
        [ib, ic, ia],
        "shift ,: every one from after the leader"
    );
    press_bare(&mut d, ',', input::Mods { alt: true, ..plain });
    assert_eq!(
        d.app.input.selection,
        [ib, ic, ia],
        "alt ,: no entry, no change"
    );
    // The general's pick is its group's record (§57.1).
    d.app.input.selection.clear();
    press_bare(&mut d, '/', ctrl);
    assert_eq!(d.app.input.selection, record, "ctrl /: the general's group");
}

/// The unit the object number `o` of slot 0 is.
fn record_unit(d: &Driver, o: sim::observe::ObjId) -> usize {
    let sim = d.app.world.runner.sim();
    (0..sim.units.len())
        .find(|&i| sim.units[i].owner == o.who && sim.units[i].index == o.o)
        .expect("a unit under the object number")
}

/// **P27's wiring** (the pass of 2026-12-17, fifth; the sound reader's N7):
/// the listener `tick` hands the engine is the window's own camera, the
/// nearest fixed zoom and the window's width. `Driver` runs with no audio
/// and every engine test calls `poll_in` with a listener of its own, so a
/// tick that passed the wrong zoom or no size culled wrongly under green.
/// At the pinned camera and 1,920 wide the window's halves are 7,680 and
/// 13,824 (`docs/FORMATS.md`, the sound tables); at 960 wide there are 7
/// bins of 128 and the halves are 3,584 and 6,451. With no size the width
/// is the pinned screen's.
#[test]
fn the_tick_s_listener_is_the_window_s_camera() {
    let Some(mut d) = Driver::game() else {
        return;
    };
    d.app.camera = pinned_camera();
    d.app.camera.loc_x = 20_000.0;
    d.app.camera.loc_y = 20_000.0;
    let l = d.app.listener();
    assert_eq!(l.half_extents(), Some((7_680, 13_824)), "at 1,920 wide");
    assert!(
        l.contains(sim::Pos::new(20_000, 20_000)),
        "under the camera"
    );
    assert!(
        !l.contains(sim::Pos::new(50_000, 20_000)),
        "a fight across the map is outside the window"
    );
    d.app.bare = Some(Bare {
        size: (960, 1080),
        ms: 0,
    });
    assert_eq!(
        d.app.listener().half_extents(),
        Some((3_584, 6_451)),
        "at 960 wide: the listener reads the window's width"
    );
    let headless = audio::AudioListener::from_camera(&pinned_camera(), PINNED_SPRITE_ZOOM.0, None);
    assert_eq!(
        headless.half_extents(),
        Some((7_680, 13_824)),
        "with no size the width is the pinned screen's"
    );
}

mod acts;
mod capture;
mod chat;
mod console;
mod controls;
mod drag_form;
mod effects;
mod endwin;
pub(crate) mod grid;
mod hotkeys;
mod key_oracle;
mod keys;
mod map_right;
mod modal;
mod orders;
mod panels;
mod playback;
mod press;
mod scroll;
mod spells;
mod windows;

/// **Parked 5356a, diagnosed** (item 5364, `docs/CLIENT_INPUT.md` §68):
/// what answers a second press at a unit's pixel once frames have stepped
/// is the walk, not the selection. At the opening slot 0's `(0, 1)` stands
/// at its pixel; a press there takes it, and with no frame stepped (the
/// first tick rebases the clock) so does a second. From frame 6 the
/// citizen walks, as the original's does (the harness lobby plays in
/// lockstep, run1560); by frame 14 its sphere no longer meets the pixel's
/// sight and the town center's box, behind it, is all the pixel holds. A
/// press at the citizen's new pixel takes it again.
#[test]
fn a_press_follows_the_citizen_off_its_pixel() {
    let Some(mut d) = Driver::game() else {
        return;
    };
    let left = MouseButton::Left;
    let (u, (x, y)) = *pairable(&d)
        .first()
        .expect("the opening screen holds two units of one type");
    let unit = |d: &Driver| {
        let scene = d.app.world.runner.scene(Some(0));
        let v = scene
            .units
            .into_iter()
            .find(|v| v.id == u)
            .expect("the unit");
        (v.pos, v.z)
    };
    let at_start = unit(&d);
    d.click(left, x, y);
    assert_eq!(d.app.input.selection, [u], "a press at ({x}, {y}) takes it");
    // A present that steps no frame: the same pixel takes it again.
    d.tick(10_000);
    assert_eq!(d.app.world.runner.frame(), 1, "the first tick rebases");
    d.click(left, x, y);
    assert_eq!(
        d.app.input.selection,
        [u],
        "no frame stepped, the pixel holds it"
    );
    // Thirteen frames: the citizen has walked.
    let mut now = 10_000;
    while d.app.world.runner.frame() < 14 {
        now += 100;
        d.tick(now);
    }
    assert_eq!(d.app.world.runner.frame(), 14);
    let (pos, z) = unit(&d);
    assert_eq!(
        (at_start, (pos, z)),
        (
            (sim::Pos { x: 4248, y: 28680 }, 496),
            (sim::Pos { x: 4099, y: 28449 }, 496)
        ),
        "the citizen's walk, frame 1 to frame 14"
    );
    // What the old pixel's sight meets now: the citizen's sphere misses,
    // the town center's box does not.
    let scene = d.app.world.runner.scene(Some(0));
    let terrain = d.app.world.runner.terrain();
    let view = input::View {
        matrix: d.app.camera.to_screen_matrix(),
        screen: pinned_screen(),
        size: d.app.size(),
        scene: &scene,
        terrain: &terrain,
        sim: None,
        cells: &[],
        bar: false,
    };
    let s = view.sight(x, y).expect("the pixel's sight");
    let v = scene.units.iter().find(|v| v.id == u).expect("the unit");
    assert_eq!(
        input::unit_score(&view, &s, v, &d.app.input.volumes, x, y),
        Some(None),
        "the citizen's sphere still meets ({x}, {y})"
    );
    d.click(left, x, y);
    assert_eq!(
        d.app.input.selection,
        [sim::observe::ObjId { who: 0, o: 2001 }],
        "the pixel ({x}, {y}) after the walk"
    );
    assert!(d.app.input.building && d.app.input.picked.is_none());
    // Where the citizen stands now, a press takes it again.
    let a = render::camera::world_to_screen(
        &d.app.camera.to_screen_matrix(),
        &pinned_screen(),
        pos.x,
        pos.y,
        z,
        d.app.size(),
    );
    // Apart in time, and stepping no frame.
    d.app.bare.as_mut().expect("bare").ms = now + 1_000;
    d.click(left, a.x, a.y);
    assert_eq!(
        d.app.input.selection,
        [u],
        "a press at its new pixel ({}, {})",
        a.x,
        a.y
    );
}
