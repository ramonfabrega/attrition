use super::*;
use crate::driven::{Driver, ch, named};
use rondata::recgame;
use winit::keyboard::NamedKey;

/// A scratch directory of `tag`'s own, gone before the test.
fn scratch(tag: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("attrition-5500-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    p
}

/// The recorded games in `dir`, by name; a stray partial file fails.
fn games(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .collect();
    out.sort();
    for p in &out {
        assert!(p.extension().is_some_and(|e| e == "rcx"), "{}", p.display());
    }
    out
}

fn closes_on(path: &Path) -> i64 {
    let rec = recgame::read(path.to_str().unwrap()).unwrap();
    i64::from(rec.packages.last().unwrap().frame)
}

/// The harness game's page under `--kept dir`, and the game started.
fn started(dir: &Path) -> Option<Driver> {
    let saves = dir.with_extension("saves");
    let mut d = Driver::page_with(&[
        "--kept",
        dir.to_str().unwrap(),
        "--saves",
        saves.to_str().unwrap(),
    ])?;
    d.start();
    Some(d)
}

/// The clock on by `ms` in presents of 10 ms.
fn play(d: &mut Driver, ms: u64) {
    let at = d.app.bare.map_or(0, |b| b.ms);
    for t in (at..=at + ms).step_by(10) {
        d.tick(t);
    }
}

/// The original's name: `String::time_stamp`'s parts in its order, as the
/// files of its own on this machine read
/// (`Playback - 2026.08.26 10'03'41 (Wed).rcx`).
#[test]
fn a_game_is_named_as_the_original_names_it() {
    let s = stamp();
    let shape: String = s
        .strip_prefix("Playback - ")
        .unwrap()
        .chars()
        .map(|c| match c {
            '0'..='9' => '0',
            'A'..='Z' => 'A',
            'a'..='z' => 'a',
            c => c,
        })
        .collect();
    assert_eq!(shape, "0000.00.00 00'00'00 (Aaa)", "{s}");
}

/// **Every end a game comes to in the window closes its file** on the
/// game's last frame: RETURN TO LOBBY, ctrl Q answered, the end window's
/// Quit, a LOAD GAME over the live game, and the loop's own end, which is
/// the close button's and Cmd Q's. Each is a new file, and no earlier one
/// is touched.
#[test]
fn every_end_closes_the_game_s_file() {
    use crate::playfeel::MenuAction;
    use winit::event::MouseButton;
    let dir = scratch("ends");
    let Some(mut d) = started(&dir) else {
        return;
    };
    let mut before: Vec<(PathBuf, Vec<u8>)> = Vec::new();
    let mut names = Vec::new();
    // The file the last end closed, on frame `last`.
    let mut ended = |what: &str, last: i64| {
        let now = games(&dir);
        let new: Vec<&PathBuf> = now
            .iter()
            .filter(|p| before.iter().all(|(b, _)| b != *p))
            .collect();
        assert_eq!(new.len(), 1, "{what} left {new:?}");
        assert_eq!(closes_on(new[0]), last, "{what}'s file");
        for (p, bytes) in &before {
            assert_eq!(&std::fs::read(p).unwrap(), bytes, "{what} wrote {p:?}");
        }
        names.push(new[0].clone());
        before.push((new[0].clone(), std::fs::read(new[0]).unwrap()));
    };

    play(&mut d, 1_000);
    d.open_menu();
    let (x, y) = d.menu_button(MenuAction::Lobby);
    d.click(MouseButton::Left, x, y);
    let last = d.app.world.runner.frame();
    assert!(last > 10 && d.app.recording.is_none() && d.app.kept.is_none());
    ended("RETURN TO LOBBY", last);
    let note = d.app.page.as_ref().unwrap().note.clone().unwrap();
    assert!(note.starts_with("GAME KEPT: Playback - "), "{note}");

    d.start();
    play(&mut d, 1_000);
    d.app.ctrl = true;
    d.key(ch("q"));
    d.app.ctrl = false;
    d.key(named(NamedKey::Enter));
    assert!(d.app.page.is_some());
    let last = d.app.world.runner.frame();
    ended("ctrl Q", last);

    d.start();
    play(&mut d, 1_000);
    let play_as = i32::from(d.app.input.player);
    let frame = d.app.world.runner.frame() as i32;
    let resign = rondata::commands::Command::Resign { play: play_as };
    d.app.issue_minted((frame, play_as, vec![resign.clone()]));
    play(&mut d, 1_000);
    assert!(d.app.end.open, "the end window did not open");
    d.app.end_act(crate::endwin::Act::Leave);
    assert!(d.app.page.is_some());
    let last = d.app.world.runner.frame();
    ended("the end window's Quit", last);

    d.start();
    play(&mut d, 500);
    let saved = d.app.save_game().expect("SAVE GAME");
    let at = d.app.world.runner.frame();
    play(&mut d, 1_000);
    let last = d.app.world.runner.frame();
    assert_eq!(d.app.load_game().expect("LOAD GAME"), saved);
    assert_eq!(d.app.world.runner.frame(), at);
    let _ = d
        .app
        .kept
        .as_mut()
        .expect("the loaded game is kept")
        .settled();
    // The loaded game has a file of its own already, on the saved frame.
    let now = games(&dir);
    let loaded = now.iter().find(|p| closes_on(p) == at).unwrap().clone();
    let hidden = dir.with_extension("hidden");
    std::fs::rename(&loaded, &hidden).unwrap();
    ended("LOAD GAME", last);
    std::fs::rename(&hidden, &loaded).unwrap();

    play(&mut d, 1_000);
    let _ = d.app.close_recording();
    let last = d.app.world.runner.frame();
    assert!(last > at);
    ended("the window's end", last);
    // The end twice: `exiting`, then `main` after the loop.
    assert_eq!(d.app.close_recording(), None);
    assert_eq!(games(&dir).len(), 5);
    let third = recgame::read(names[2].to_str().unwrap()).unwrap();
    assert!(
        third
            .packages
            .iter()
            .any(|p| { rondata::commands::decode(&p.data).is_ok_and(|c| c.contains(&resign)) })
    );
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(dir.with_extension("saves"));
}

/// **The running file**: written at the start, then again each [`EVERY`]
/// frames, one file all along and always whole, at the slowest speed less
/// than a minute behind. A directory that cannot be written stops nothing,
/// and the first write that can be made is.
#[test]
fn the_running_file_is_never_a_minute_behind() {
    assert!(EVERY * i64::from(crate::pace::TIMINGS[0]) < 60_000);
    let dir = scratch("running");
    // A file where the directory should be: no write can be made.
    std::fs::write(&dir, b"").unwrap();
    let Some(mut d) = started(&dir) else {
        let _ = std::fs::remove_file(&dir);
        return;
    };
    play(&mut d, 2_000);
    let kept = |d: &mut Driver| d.app.kept.as_mut().unwrap().settled();
    assert_eq!(kept(&mut d), (None, 0));
    assert!(d.app.world.runner.frame() > 20, "the game stopped");
    std::fs::remove_file(&dir).unwrap();

    let mut at = Vec::new();
    for _ in 0..40 {
        play(&mut d, 1_000);
        let (path, frame) = kept(&mut d);
        let now = d.app.world.runner.frame();
        if let Some(path) = path {
            assert_eq!(games(&dir), std::slice::from_ref(&path));
            assert_eq!(closes_on(&path), frame);
            assert!(now - frame <= EVERY + 1, "{now} played, {frame} kept");
            if at.last() != Some(&frame) {
                at.push(frame);
            }
        }
    }
    assert!(at.len() >= 2, "written on {at:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// **No earlier game is written over**: two games of one second each keep
/// their own file. And with the profile's `RECORD_GAMES` clear nothing is
/// kept, as the original's `Game::run` keeps nothing.
#[test]
fn a_name_that_stands_is_left_alone_and_the_profile_s_bit_is_asked() {
    let dir = scratch("names");
    let Some(mut d) = started(&dir) else {
        return;
    };
    let frame = d.app.world.runner.frame();
    let game = d.app.recording.as_ref().unwrap().snapshot(frame);
    std::fs::remove_dir_all(&dir).ok();
    let _ = d.app.kept.take().map(|mut k| k.settled());
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("same.rcx"), b"an earlier game").unwrap();
    for name in ["same 2.rcx", "same 3.rcx"] {
        let got = Kept::named(&dir, "same".into()).close(&game).unwrap();
        assert_eq!(got, dir.join(name));
    }
    assert_eq!(
        std::fs::read(dir.join("same.rcx")).unwrap(),
        b"an earlier game"
    );
    assert_eq!(games(&dir).len(), 3);
    let _ = std::fs::remove_dir_all(&dir);

    // The live game asked again, with the bit clear and with it set.
    d.app.input.prefs.prefs &= !crate::endwin::RECORD_GAMES;
    d.app.keep_game();
    assert!(d.app.kept.is_none(), "kept with the bit clear");
    play(&mut d, 500);
    assert!(!dir.exists());
    d.app.input.prefs.prefs |= crate::endwin::RECORD_GAMES;
    d.app.keep_game();
    assert!(
        d.app
            .kept
            .take()
            .is_some_and(|mut k| k.settled().0.is_some())
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// **What a write costs the frame's thread** at a long game's size: a
/// group and a move every other frame for 60,000 frames, over an hour at
/// Normal, against the 20 ms ceiling of `render::clock::CLOCK`'s p99. The
/// best of ten, so a busy host does not fail it. The writer's own time is
/// printed; it is not the frame's.
#[test]
fn a_long_game_s_write_costs_the_frame_little() {
    let dir = scratch("cost");
    let Some(mut d) = started(&dir) else {
        return;
    };
    let rec = d.app.recording.as_mut().unwrap();
    let group = rondata::commands::Command::Group {
        who: 0,
        objects: (0..40).collect(),
    };
    for f in (2..60_000).step_by(2) {
        let halt = rondata::commands::Command::Stance { stance: 1 };
        rec.order(&(f, 0, vec![group.clone(), halt]), false)
            .unwrap();
    }
    let time = |f: &mut dyn FnMut()| {
        let t = std::time::Instant::now();
        f();
        t.elapsed()
    };
    let frame = (0..10)
        .map(|_| time(&mut || drop(rec.snapshot(60_000))))
        .min()
        .unwrap();
    let game = rec.snapshot(60_000);
    let mut size = 0;
    let bytes = time(&mut || size = game.bytes().unwrap().len());
    println!("30,000 orders: {frame:?} on the frame, {bytes:?} on the writer, {size} bytes");
    assert!(frame.as_millis() < 5, "{frame:?}");
    let _ = d.app.kept.take().map(|mut k| k.settled());
    let _ = std::fs::remove_dir_all(&dir);
}
