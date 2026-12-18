//! **P21: the six windows** (item 5376, `docs/CLIENT_INPUT.md` §75):
//! `Console::exec_keymap@007c2ce0`'s arms that open a window. Alt S
//! (entry 103) and alt L (104) are the save and load screens, here the
//! menu's SAVE GAME and LOAD GAME (item 5318); ctrl alt S (9) toggles the
//! scene's `SCREENSHOT` flag, which the next drawn frame reads, shoots and
//! toggles back (`Game::loop_render@005917e0`). Shift alt N (5), ctrl alt Z
//! (74) and ctrl alt X (75) open the multiplayer stats window, the script
//! editor and the script log, which v1 cuts: here they do nothing, and are
//! not counted. Each pressed through the window's own key path.
use super::*;

fn with(d: &mut Driver, mods: input::Mods, f: impl FnOnce(&mut Driver)) {
    d.app.input.mods = mods;
    d.app.ctrl = mods.ctrl;
    f(d);
    d.app.ctrl = false;
    d.app.input.mods = input::Mods::default();
}

const fn mods(shift: bool, ctrl: bool, alt: bool) -> input::Mods {
    input::Mods { shift, ctrl, alt }
}

#[test]
fn the_original_s_window_keys_act_here() {
    let tmp = std::env::temp_dir().join(format!("attrition-5376-driven-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let saves = tmp.join("saves");
    let shots = tmp.join("shots");
    let saves_arg = saves.to_str().expect("a UTF-8 temp path").to_string();
    let shots_arg = shots.to_str().expect("a UTF-8 temp path").to_string();
    let Some(mut d) = Driver::page_with(&["--saves", &saves_arg, "--screenshots", &shots_arg])
    else {
        return;
    };
    d.start();
    d.tick(0);
    d.tick(500);
    let own: Vec<_> = d
        .app
        .world
        .runner
        .scene(Some(0))
        .units
        .iter()
        .filter(|u| u.owner == 0)
        .take(2)
        .map(|u| u.id)
        .collect();
    d.app.input.selection = own.clone();
    let quiet = |d: &Driver| {
        (
            d.app.camera,
            d.app.input.selection.clone(),
            d.app.issued.len(),
            d.app.fed.len(),
            d.app.minted.len(),
            d.app.input.menu,
            d.app.input.paused,
        )
    };

    // The three v1 cuts: nothing at all.
    let before = quiet(&d);
    for (m, c) in [
        (mods(true, false, true), "n"),
        (mods(false, true, true), "z"),
        (mods(false, true, true), "x"),
    ] {
        with(&mut d, m, |d| d.key(ch(c)));
        assert_eq!(quiet(&d), before, "{m:?} {c} did something");
    }
    assert!(!saves.exists() && !shots.exists(), "a cut key wrote a file");

    // Ctrl alt S: the flag toggled, twice back; no file until a frame is
    // drawn, and no other effect.
    with(&mut d, mods(false, true, true), |d| d.key(ch("s")));
    assert!(d.app.shot_owed, "ctrl alt S owes the next frame's shot");
    assert_eq!(quiet(&d), before, "ctrl alt S did something else");
    with(&mut d, mods(false, true, true), |d| d.key(ch("s")));
    assert!(!d.app.shot_owed, "a second ctrl alt S toggles it back");
    assert!(!saves.exists(), "ctrl alt S saved the game");
    let shot = write_screenshot(&shots, &[0x10, 0x20, 0x30, 0xff], (1, 1)).expect("a shot");
    assert_eq!(shot, shots.join("shot-0001.bmp"));
    let bytes = std::fs::read(&shot).expect("the shot reads");
    assert_eq!(&bytes[..2], b"BM");
    assert_eq!(&bytes[54..57], &[0x30, 0x20, 0x10], "the pixel, BGR");
    let next = write_screenshot(&shots, &[0; 4], (1, 1)).expect("a second shot");
    assert_eq!(next, shots.join("shot-0002.bmp"), "the next free number");

    // Alt S: the menu's SAVE GAME, the game goes on.
    let frame = d.app.world.runner.frame();
    let state = d.app.world.runner.scene(None);
    with(&mut d, mods(false, false, true), |d| d.key(ch("s")));
    let file = saves.join("game-0001.rcx");
    assert!(file.is_file(), "alt S wrote {}", file.display());
    assert_eq!(quiet(&d), before, "alt S did something else");
    d.tick(2_000);
    assert!(d.app.world.runner.frame() > frame, "the game went on");

    // Alt L: the menu's LOAD GAME, the newest save on its frame.
    with(&mut d, mods(false, false, true), |d| d.key(ch("l")));
    let _ = std::fs::remove_dir_all(&tmp);
    assert_eq!(
        d.app.world.runner.frame(),
        frame,
        "alt L stands on the saved frame"
    );
    assert!(
        d.app.world.runner.scene(None) == state,
        "alt L loads the saved game"
    );
    assert!(
        d.app.playing && !d.app.input.menu,
        "alt L hands the window back"
    );
}
