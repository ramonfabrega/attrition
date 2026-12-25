use super::*;
use rondata::commands::{Command, decode};

fn empty() -> Recording {
    Recording {
        path: None,
        header: Arc::default(),
        leader: crate::input::Input::default().leader_options(0),
        orders: vec![],
        paused: false,
    }
}

#[test]
fn turns_preserve_order_and_pause_boundaries() {
    let mut r = empty();
    let order = |cmd| (30, 0, vec![cmd]);
    r.accept(&order(Command::Stance { stance: 1 }), false)
        .unwrap();
    r.accept(&order(Command::Pause { state: 1 }), true).unwrap();
    r.accept(&order(Command::Pause { state: 0 }), false)
        .unwrap();
    r.accept(&order(Command::Stance { stance: 2 }), false)
        .unwrap();
    let packages = recgame::minted_packages(r.leader, &r.orders, 31).unwrap();
    let frames: Vec<_> = packages.iter().map(|p| p.frame).collect();
    assert_eq!(frames, [0, 30, 30, 31]);
    assert_eq!(
        decode(&packages[1].data).unwrap(),
        [Command::Stance { stance: 1 }, Command::Pause { state: 1 }]
    );
    assert_eq!(
        decode(&packages[2].data).unwrap(),
        [Command::Pause { state: 0 }, Command::Stance { stance: 2 }]
    );
}

/// `pass-1236/reader-c/typeclick.py`, run on the original: with 452 bytes
/// standing, a click's twenty `come_out`s of 11 bytes put five in, 507. The
/// sixth is dropped alone, and a shorter command after it still goes in.
#[test]
fn a_command_that_does_not_fit_is_dropped_alone() {
    let mut r = empty();
    let size = |r: &Recording| rondata::commands::encode(&r.orders[0].2).len();
    r.accept(&(1, 0, vec![Command::Begin; 452]), false).unwrap();
    assert_eq!(size(&r), 452);
    let outs: Vec<_> = (1..=20)
        .map(|o| Command::ComeOut { who: 0, o, uid: 0 })
        .collect();
    let taken = r.accept(&(1, 0, outs.clone()), false).unwrap();
    assert_eq!((&taken.2[..], size(&r)), (&outs[..5], 507));
    // The sixth and one short command: only the short one stands.
    let mixed = vec![outs[5].clone(), Command::Begin];
    let taken = r.accept(&(1, 0, mixed), false).unwrap();
    assert_eq!((taken.2, size(&r)), (vec![Command::Begin], 508));
    // To the last byte, and not one past it.
    r.accept(&(1, 0, vec![Command::Begin; 9]), false).unwrap();
    assert_eq!(size(&r), 512);
    let pause = (1, 0, vec![Command::Pause { state: 1 }]);
    assert!(r.accept(&pause, true).is_none());
    assert_eq!(size(&r), 512);
    assert!(!r.paused, "a pause that did not fit pauses nothing");
    r.accept(&(2, 0, vec![Command::Begin]), false).unwrap();
}

/// `pass-1238/reader-e/group_full.py`, run on the original
/// (`docs/CLIENT_INPUT.md` §143): N bytes standing, a right press of K
/// Citizens on an enemy's unit, the bytes after. A `group` that does not go
/// in takes its command with it (`CommandManager::issue_spell@00941b80`
/// :27-:30's shape), though the command alone would fit.
#[test]
fn a_group_that_does_not_fit_takes_its_command() {
    let size = |r: &Recording| rondata::commands::encode(&r.orders[0].2).len();
    let attack = Command::Attack {
        ox: 5,
        whom: 0,
        ignore: 0,
        queued: 2,
    };
    for (standing, members, after, went) in [
        (422, 35, 512, 2),
        (423, 35, 496, 1),
        (452, 35, 452, 0),
        (491, 1, 496, 1),
        (507, 1, 512, 1),
        (508, 1, 508, 0),
    ] {
        let mut r = empty();
        r.accept(&(1, 0, vec![Command::Begin; standing]), false)
            .unwrap();
        let group = Command::Group {
            who: 0,
            objects: (0..members).collect(),
        };
        let order = vec![group, attack.clone()];
        let taken = r.accept(&(1, 0, order.clone()), false);
        let taken = taken.map_or(vec![], |o| o.2);
        assert_eq!(
            (&taken[..], size(&r)),
            (&order[..went], after),
            "{standing} standing, {members} selected"
        );
    }
    // The next `group` that goes in carries its own again.
    let mut r = empty();
    r.accept(&(1, 0, vec![Command::Begin; 452]), false).unwrap();
    let group = |n: i16| Command::Group {
        who: 0,
        objects: (0..n).collect(),
    };
    let order = vec![group(35), attack.clone(), group(1), attack];
    let taken = r.accept(&(1, 0, order.clone()), false).unwrap();
    assert_eq!(taken.2, order[2..]);
}

#[test]
fn the_window_recording_rebuilds_byte_for_byte() {
    let Some(root) = crate::driven::install() else {
        return;
    };
    let file = PathBuf::from(std::env::var_os("HOME").unwrap())
        .join("ron-data/lab-experiments/2026-11-17-codex-live-recording/window-short.rcx");
    let logs = crate::world::gamelog_dir();
    if !logs.is_dir() {
        eprintln!("skipping window recording: no local recordings directory");
        return;
    }
    let roster = rondata::lobby::Roster::read(Path::new(&root)).unwrap();
    let choices = Choices::harness(&roster).unwrap();
    let mut r = Recording::open(
        &file.with_extension("test-only-unused"),
        &choices,
        Path::new(&root),
        empty().leader,
    )
    .unwrap();
    use crate::input::{Event, View};
    // Window-content pixels (the macOS title bar is outside the view).
    let events = [
        Event::Press { x: 503, y: 306 },
        Event::RightPress { x: 334, y: 374 },
        Event::Press { x: 562, y: 257 },
        Event::Key('v'),
    ];
    let mut world = crate::world::World::open_game(
        Path::new(&root),
        &logs,
        crate::world::Game::Page(Box::new(choices)),
    )
    .unwrap();
    let mut input = crate::input::Input::new(0);
    input.roster = world.names.roster.clone();
    world.runner.issue(&(0, 0, vec![r.leader.clone()]));
    world.run_to(30);
    for event in events {
        let scene = world.runner.scene(Some(0));
        let terrain = world.runner.terrain();
        let size = (960, 540);
        let view = View {
            matrix: crate::pinned_camera().to_screen_matrix(),
            screen: crate::pinned_screen(),
            size: Some(size),
            scene: &scene,
            terrain: &terrain,
            sim: Some(world.runner.sim()),
            cells: &[],
            bar: false,
        };
        if let Some(order) = r.event(&mut input, size, 30, event, &view) {
            world.runner.issue(&order);
        }
    }
    assert_eq!(r.orders.len(), 1, "both events share one turn");
    assert_eq!(r.orders[0].2.len(), 4, "{:?}", r.orders);
    world.run_to(427);
    r.accept(&(427, 0, vec![Command::Pause { state: 1 }]), true)
        .unwrap();
    let bytes = r.finish(world.runner.frame()).unwrap();
    assert_eq!(
        (bytes.len(), sim::mapgen::adler32(&bytes)),
        (59_249, 4_192_178_550),
        "{:?}",
        r.orders
    );
    if let Ok(expected) = std::fs::read(file) {
        assert!(
            bytes == expected,
            "every byte of the original-played window file"
        );
    }
}

/// **The window records with no donor** (item 4834, `docs/RECGAME.md`
/// §16.8): an empty logs directory, no `.rcx` anywhere, and the header is
/// the install's. Seen red on `30972eb6`: "no finished donor recording".
#[test]
fn the_window_records_from_the_install_alone() {
    let Some(root) = crate::driven::install() else {
        return;
    };
    let tmp = std::env::temp_dir().join(format!("attrition-4834-{}", std::process::id()));
    let logs = tmp.join("empty-logs");
    std::fs::create_dir_all(&logs).unwrap();
    let roster = rondata::lobby::Roster::read(Path::new(&root)).unwrap();
    let choices = Choices::harness(&roster).unwrap();
    // The donor scan read `RON_RECGAME_DIR` before `--logs`; neither is read.
    let opened = Recording::open(
        &tmp.join("ours.rcx"),
        &choices,
        Path::new(&root),
        empty().leader,
    );
    let _ = std::fs::remove_dir_all(&tmp);
    let r = opened.expect("the window records with no donor");
    let rules = r.header.rules.as_ref().expect("a rules section");
    assert!(rondata::recgame::write(&r.header).len() > rondata::rules_section::RULES_SECTION_BYTES);
    assert_eq!(rules.marker, 0x92);
}

/// The scene and the three sums a frame of a world is, for comparing two.
fn state(world: &crate::world::World) -> (i64, sim::observe::Scene, [u32; 3]) {
    let sim = world.runner.sim();
    (
        world.runner.frame(),
        world.runner.scene(None),
        [
            sim.checksum_items_adler(),
            sim.checksum_goods_adler(),
            sim.checksum_cities_adler(),
        ],
    )
}

/// **P25: a game saved on a frame and loaded is the live game on that
/// frame** (item 5318, `docs/CLIENT_INPUT.md` §46.2). The harness game is
/// given a selection and a move by the window's own events on frame 30,
/// saved on frame 90 and played on; the file loaded stands on frame 90
/// with the live game's scene and sums, and both stay equal for 60 frames
/// more. The same game with no order parts from it, so the order reached
/// the state; the loaded game saved again is the same file byte for byte.
#[test]
fn a_game_saved_and_loaded_is_the_live_game_on_its_frame() {
    let Some(root) = crate::driven::install() else {
        return;
    };
    let tmp = std::env::temp_dir().join(format!("attrition-5318-{}", std::process::id()));
    let logs = tmp.join("empty-logs");
    std::fs::create_dir_all(&logs).unwrap();
    let roster = rondata::lobby::Roster::read(&root).unwrap();
    let choices = Choices::harness(&roster).unwrap();
    assert_eq!(
        choices_of(
            &Recording::begin(&choices, &root, empty().leader)
                .unwrap()
                .header,
            &roster
        )
        .unwrap()
        .settings,
        choices.settings,
        "the header's choices are the page's"
    );
    let open = || {
        crate::world::World::open_game(
            &root,
            &logs,
            crate::world::Game::Page(Box::new(choices.clone())),
        )
        .unwrap()
    };
    let mut r = Recording::begin(&choices, &root, empty().leader).unwrap();
    let mut live = open();
    let mut idle = open();
    let mut input = crate::input::Input::new(0);
    input.roster = live.names.roster.clone();
    for w in [&mut live, &mut idle] {
        w.runner.issue(&(0, 0, vec![r.leader.clone()]));
        w.run_to(30);
    }
    use crate::input::{Event, View};
    for event in [
        Event::Press { x: 503, y: 306 },
        Event::RightPress { x: 334, y: 374 },
    ] {
        let scene = live.runner.scene(Some(0));
        let terrain = live.runner.terrain();
        let view = View {
            matrix: crate::pinned_camera().to_screen_matrix(),
            screen: crate::pinned_screen(),
            size: Some((960, 540)),
            scene: &scene,
            terrain: &terrain,
            sim: Some(live.runner.sim()),
            cells: &[],
            bar: false,
        };
        if let Some(order) = r.event(&mut input, (960, 540), 30, event, &view) {
            live.runner.issue(&order);
        }
    }
    assert_eq!(r.orders.len(), 1, "the move is one package: {:?}", r.orders);
    live.run_to(90);
    idle.run_to(90);
    let file = next_save(&tmp);
    assert_eq!(file, tmp.join("game-0001.rcx"));
    assert_eq!(r.save_to(&file, 90).unwrap(), 1);
    assert_eq!(newest_save(&tmp).as_deref(), Some(file.as_path()));
    let mut loaded = load(&file, &root, &logs).unwrap();
    let ours = state(&live);
    assert_eq!(ours.0, 90);
    assert_ne!(state(&idle), ours, "the move reached the state by frame 90");
    assert!(
        state(&loaded.world) == ours,
        "the loaded game is the live game on frame 90"
    );
    let again = tmp.join("again.rcx");
    loaded.recording.save_to(&again, 90).unwrap();
    let (a, b) = (
        std::fs::read(&file).unwrap(),
        std::fs::read(&again).unwrap(),
    );
    for w in [&mut live, &mut loaded.world] {
        w.run_to(150);
    }
    let _ = std::fs::remove_dir_all(&tmp);
    assert!(a == b, "the loaded game saved again is the same file");
    assert!(
        state(&loaded.world) == state(&live),
        "the loaded game stays the live game to frame 150"
    );
}
