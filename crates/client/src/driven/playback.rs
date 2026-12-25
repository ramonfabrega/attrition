//! **F40: View Playback** (item 5524, `docs/CLIENT_INPUT.md` §142): the end
//! window's button plays the game just played from frame 0, its file's
//! packages through the turn pump and nothing of the person's. The live
//! game's states are held to its own playback's, frame for frame.
use super::*;
use crate::endwin::Button;
use rondata::commands::Command;
use std::sync::Arc;

/// A world on a frame: the frame, the generator's seed, and the eleven
/// lines `CheckSums` sums besides it, the buildings' drawn piece left out
/// (this crate's caller names no art to it).
type State = (i64, u32, [u32; 11]);

fn state(world: &World) -> State {
    let s = world.runner.sim();
    (
        world.runner.frame(),
        s.rng.seed,
        [
            s.checksum_world_adler(),
            s.checksum_leaders_adler(),
            s.checksum_cities_adler(),
            s.checksum_builds_adler(&|_| 0),
            s.checksum_units_adler(),
            s.checksum_guys_adler(),
            s.checksum_groups_adler(),
            s.checksum_goods_adler(),
            s.checksum_items_adler(),
            s.checksum_ammo_adler().unwrap_or(0),
            s.checksum_deaths_adler().unwrap_or(0),
        ],
    )
}

/// The clock on until the window has stepped one frame; `false` when it
/// steps none in a second (a modal window, a pause).
fn one_frame(d: &mut Driver) -> bool {
    let from = d.app.world.runner.frame();
    let at = d.app.bare.map_or(0, |b| b.ms);
    for ms in (0..1_000).step_by(5) {
        d.tick(at + ms);
        let now = d.app.world.runner.frame();
        assert!(now <= from + 1, "one present stepped {} frames", now - from);
        if now > from {
            return true;
        }
    }
    false
}

/// Every frame's state from here to frame `to`, or to where the window
/// stops stepping.
fn walk(d: &mut Driver, to: i64) -> Vec<State> {
    let mut out = vec![state(&d.app.world)];
    while d.app.world.runner.frame() < to && one_frame(d) {
        out.push(state(&d.app.world));
    }
    out
}

/// A unit of slot 0's clicked, and the ground beside it right-clicked.
fn send_a_unit(d: &mut Driver, nth: usize, by: (i32, i32)) {
    let (_, (x, y)) = own_on_screen(d)[nth];
    d.click(MouseButton::Left, x, y);
    d.click(MouseButton::Right, x + by.0, y + by.1);
}

/// A chat of `text` typed on the game's own line.
fn chat(d: &mut Driver, text: &str) {
    d.key(named(NamedKey::Enter));
    for c in text.chars() {
        d.key(ch(&c.to_string()));
    }
    d.key(named(NamedKey::Enter));
}

/// The person at the window: a unit sent, the Delete key on it, a chat, and
/// an order minted outside the input layer (the diplomacy screen's door).
/// How many orders each gave.
fn acts(d: &mut Driver) -> [usize; 4] {
    let given = |d: &Driver| d.app.minted.len() + d.app.issued.len();
    let mut at = given(d);
    let mut since = |d: &Driver| {
        let n = given(d) - at;
        at += n;
        n
    };
    send_a_unit(d, 0, (120, 90));
    assert!(!d.app.input.selection.is_empty(), "a press selects");
    let press = since(d);
    d.key(named(NamedKey::Delete));
    let key = since(d);
    chat(d, "hello");
    let chat = since(d);
    let frame = d.app.world.runner.frame() as i32;
    d.app
        .issue_minted((frame, 0, vec![Command::Stance { stance: 1 }]));
    [press, key, chat, since(d)]
}

/// The harness game played by its person to frame 120, two moves and a chat
/// in it, and every state it stood in.
fn played() -> Option<(Driver, Vec<State>)> {
    let mut d = Driver::game()?;
    let mut live = walk(&mut d, 20);
    send_a_unit(&mut d, 0, (200, 40));
    live.extend_from_slice(&walk(&mut d, 60)[1..]);
    chat(&mut d, "hi");
    send_a_unit(&mut d, 1, (-150, 60));
    live.extend_from_slice(&walk(&mut d, 120)[1..]);
    let sent = d.app.minted.len();
    assert!(sent >= 3, "two moves and a chat: {:?}", d.app.minted);
    Some((d, live))
}

/// The bytes of the live game's file so far.
fn file(d: &Driver) -> Vec<u8> {
    let last = d.app.world.runner.frame();
    let rec = d.app.recording.as_ref().expect("every game is recorded");
    rec.snapshot(last).bytes().expect("the file is written")
}

/// The first frame on which `bytes`' playback is not in the state `live`
/// stood in, and which of the generator (0) and the eleven lines part.
fn first_parting(d: &Driver, bytes: Vec<u8>, live: &[State]) -> Option<(i64, Vec<usize>)> {
    let (mut world, _, playback) =
        recording::play_back(Arc::new(bytes), &d.app.args.install, &d.app.args.logs)
            .expect("the file plays");
    assert_eq!(world.runner.frame(), 0, "a playback opens on frame 0");
    let (first, last) = (live[0].0, live[live.len() - 1].0);
    assert_eq!(playback.last, last, "the closing package's frame");
    assert_eq!(live.len() as i64, last - first + 1, "a frame is missing");
    for &(frame, seed, lines) in live {
        world.run_to(frame);
        let ours = state(&world);
        assert_eq!(ours.0, frame);
        let mut parts: Vec<usize> = (0..11)
            .filter(|&k| ours.2[k] != lines[k])
            .map(|k| k + 1)
            .collect();
        if ours.1 != seed {
            parts.insert(0, 0);
        }
        if !parts.is_empty() {
            return Some((frame, parts));
        }
    }
    None
}

/// **The count: the live game is its own playback, state for state**, and
/// one package perturbed parts it. The second move's package has its target
/// moved by one map unit in x: the states part after that package's frame
/// and on no frame before it.
#[test]
fn a_game_is_its_own_playback_state_for_state() {
    let Some((d, live)) = played() else {
        return;
    };
    let bytes = file(&d);
    assert_eq!(first_parting(&d, bytes.clone(), &live), None);
    let mut rec = rondata::recgame::read_bytes(&bytes, "the live game").unwrap();
    let mut moved = None;
    for p in rec.packages.iter_mut().rev() {
        let mut cmds = rondata::commands::decode(&p.data).unwrap();
        let Some(Command::MoveTo { to_x, .. }) = cmds
            .iter_mut()
            .find(|c| matches!(c, Command::MoveTo { .. }))
        else {
            continue;
        };
        *to_x += 1;
        moved = Some(i64::from(p.frame));
        p.data = rondata::commands::encode(&cmds);
        break;
    }
    let moved = moved.expect("a move in the file");
    let (frame, parts) = first_parting(&d, rondata::recgame::write_gz(&rec), &live)
        .expect("a perturbed package parts the playback");
    println!("the package of frame {moved} perturbed parts on frame {frame}: {parts:?}");
    assert_eq!(frame, moved + 1, "{parts:?}");
}

/// **The button** (`EndGameWin::on_button_clicked`, `Game::run` :1157): the
/// person resigns, the end window opens, and View Playback plays the game
/// from frame 0. The person's clicks, key and chat over it mint nothing and
/// touch no state; the end window opens again on the frame it did; and the
/// button plays the same file again.
#[test]
fn view_playback_plays_the_game_just_played_and_again() {
    let Some((mut d, mut live)) = played() else {
        return;
    };
    let frame = d.app.world.runner.frame() as i32;
    d.app
        .issue_minted((frame, 0, vec![Command::Resign { play: 0 }]));
    live.extend_from_slice(&walk(&mut d, 200)[1..]);
    assert!(d.app.end.open, "the resignation ended no game");
    for round in ["the game just played", "its playback"] {
        let (x, y) = endwin::centre(&d, Button::ViewPlayback);
        d.click(MouseButton::Left, x, y);
        assert!(!d.app.end.open, "the window stayed over {round}");
        assert!(d.app.page.is_none() && d.app.playing);
        assert_eq!(d.app.world.runner.frame(), 0, "over {round}");
        assert!(d.app.recording.is_none() && d.app.kept.is_none());
        assert!(d.app.playing_back());

        let mut seen = walk(&mut d, 30);
        assert_eq!(acts(&mut d), [0; 4], "an order over {round}");
        seen.extend_from_slice(&walk(&mut d, 200)[1..]);
        let from = live[0].0 as usize;
        assert!(seen[from..] == live[..], "the states part over {round}");
        assert!(d.app.end.open, "the game's end, seen again");
    }
}

/// **The file's end decides the game unless `PlaybackContinue` says
/// otherwise** (`RecordGame::read_package@00952d90` at the end of the file,
/// run on run1164's packet by `tools/recomp/playback_end.py`, §144.1). On
/// the closing package's frame the person's acts give nothing. On the frame
/// after it, by the settings file's line: absent or 0, the decided bit
/// stands and the press and the key give nothing, the chat and the
/// diplomacy order are entered (and no turn takes them:
/// [`a_decided_game_steps_no_frame`]); 1 or 2, each gives its order.
/// Nothing records them.
#[test]
fn a_playback_s_end_gives_the_person_the_orders() {
    let Some((mut d, live)) = played() else {
        return;
    };
    let last = live[live.len() - 1].0;
    let bytes = Arc::new(file(&d));
    let mut seen = Vec::new();
    let lines = [
        "",
        "PlaybackContinue=0",
        "PlaybackContinue=1",
        "PlaybackContinue=2",
    ];
    for line in lines {
        let flags = crate::app::settings_flags(line);
        d.app.args.playback_continue = crate::parse_from(flags)
            .expect("the flags parse")
            .playback_continue;
        d.app
            .watch_file(Arc::clone(&bytes))
            .expect("the file plays");
        walk(&mut d, last);
        assert!(d.app.playing_back() && !d.app.decided(), "{line:?}");
        assert_eq!(acts(&mut d), [0; 4], "an order on the last frame, {line:?}");
        walk(&mut d, last + 1);
        assert!(!d.app.playing_back());
        seen.push((line, d.app.decided(), acts(&mut d)));
        assert!(d.app.recording.is_none() && d.app.kept.is_none());
    }
    let (decided, given) = ((true, [0, 0, 1, 1]), (false, [1; 4]));
    let want: Vec<_> = lines
        .into_iter()
        .zip([decided, decided, given, given])
        .map(|(line, (bit, orders))| (line, bit, orders))
        .collect();
    assert_eq!(
        seen, want,
        "the line, the decided bit, the four acts' orders"
    );
}

/// **The watcher's clock is not the game's** (`TurnControl::issue_speed_up@
/// 00956bf0` over a playback, run by `tools/recomp/playback_end.py`,
/// §144.2). The keys step `playback_speed` alone, to Hyper Fast where a
/// live game's stop at Fast, and send nothing; the bar's speed is the
/// game's own and stands. At the file's end the clock is the game's again,
/// on the frame after the closing package's, and the keys are orders.
#[test]
fn the_watcher_s_speed_goes_to_hyper_fast_and_ends_with_the_file() {
    let Some((mut d, live)) = played() else {
        return;
    };
    let last = live[live.len() - 1].0;
    let bytes = file(&d);
    d.app.args.playback_continue = true;
    d.app.watch_file(Arc::new(bytes)).expect("the file plays");
    let line = crate::frame::clock_line(&d.app.world);
    let given = d.app.minted.len();
    let mut seen = Vec::new();
    for key in ["+", "+", "+", "-", "-", "-", "-", "-", "+", "+", "+", "+"] {
        d.key(ch(key));
        seen.push(d.app.clock.target);
        assert_eq!(d.app.world.speed, pace::NORMAL, "{key} moved the game's");
    }
    let want = [3, 4, 4, 3, 2, 1, 0, 0, 1, 2, 3, 4].map(|s: usize| pace::TIMINGS[s]);
    assert_eq!(seen, want, "the watcher's frame time after each key");
    assert_eq!(
        crate::frame::clock_line(&d.app.world),
        line,
        "the bar's line"
    );
    assert_eq!(d.app.minted.len(), given, "a speed key gave an order");

    let mut ms = d.app.bare.map_or(0, |b| b.ms);
    while d.app.playing_back() {
        ms += 3;
        d.tick(ms);
    }
    assert_eq!(d.app.world.runner.frame(), last + 1, "steps past the end");
    assert_eq!(d.app.clock.target, pace::TIMINGS[usize::from(pace::NORMAL)]);
    for (key, speed) in [("+", 3), ("+", 3), ("-", 2)] {
        d.key(ch(key));
        assert_eq!(d.app.world.speed, speed, "{key} after the end");
        assert_eq!(d.app.clock.target, pace::TIMINGS[usize::from(speed)]);
    }
    assert_eq!(d.app.minted.len(), given + 3, "the keys after the end");
}

/// How many frames `ms` of presents 10 ms apart step.
fn frames_in(d: &mut Driver, ms: u64) -> i64 {
    let (from, at) = (d.app.world.runner.frame(), d.app.bare.map_or(0, |b| b.ms));
    for k in 1..=ms / 10 {
        d.tick(at + 10 * k);
    }
    d.app.world.runner.frame() - from
}

/// The harness game played by its person to frame 120 and resigned, the
/// end window open on the frame the game was decided; the live states.
fn resigned() -> Option<(Driver, Vec<State>)> {
    let (mut d, mut live) = played()?;
    let frame = d.app.world.runner.frame() as i32;
    d.app
        .issue_minted((frame, 0, vec![Command::Resign { play: 0 }]));
    live.extend_from_slice(&walk(&mut d, 200)[1..]);
    assert!(d.app.end.open && d.app.decided());
    Some((d, live))
}

/// **A decided game steps no frame** (item 5656, `docs/CLIENT_INPUT.md`
/// §129.1): `TurnControl::do_frame@00957dd0` returns 0 on `semaphore[0] &
/// 0x40` ahead of the solo step (`Game::loop@00591570` whole on run1164's
/// packet, no window modal, `pass-1239/reader-c/decided_loop.py`). The
/// frames of three seconds, no window open: past a file's end by the
/// settings line, after Examine Map, and on a file played past the frame it
/// resigns on. A chat and a diplomacy order given there are entered and
/// change nothing. **Red first**: ours stepped them all.
#[test]
fn a_decided_game_steps_no_frame() {
    // A second at Normal is 14 or 15 frames of 67 ms.
    let second = 14..=15;
    let mut parted = Vec::new();
    let mut row = |d: &mut Driver, name: &str, plays: bool| {
        assert!(d.app.modal().is_none() && d.app.playing, "{name}");
        assert_eq!(d.app.decided(), !plays, "{name}");
        let stood = state(&d.app.world);
        let given = acts(d);
        let stepped: Vec<i64> = (0..3).map(|_| frames_in(d, 1_000)).collect();
        let still = state(&d.app.world) == stood;
        let agrees = if plays {
            stepped.iter().all(|n| second.contains(n)) && !still
        } else {
            stepped == [0; 3] && still
        };
        if !agrees {
            parted.push(format!(
                "{name}: {stepped:?} frames, orders {given:?}, still {still}"
            ));
        }
    };

    let Some((mut d, live)) = played() else {
        return;
    };
    let last = live[live.len() - 1].0;
    let bytes = Arc::new(file(&d));
    for (name, goes_on) in [("the file's end", false), ("and PlaybackContinue", true)] {
        d.app.args.playback_continue = goes_on;
        d.app
            .watch_file(Arc::clone(&bytes))
            .expect("the file plays");
        walk(&mut d, last + 1);
        assert_eq!(d.app.world.runner.frame(), last + 1);
        row(&mut d, name, goes_on);
    }

    let (mut d, live) = resigned().expect("the harness game");
    let ended = live[live.len() - 1].0;
    // The game's file closed 40 frames past the resignation, which a game
    // that stands still no longer writes.
    let rec = d.app.recording.as_ref().expect("every game is recorded");
    let long = Arc::new(rec.snapshot(ended + 40).bytes().expect("the file"));
    d.key(named(NamedKey::Escape));
    row(&mut d, "Examine Map", false);
    let mut ran_out = false;
    for (name, goes_on) in [
        ("a file past its resignation", false),
        ("the same, PlaybackContinue, Hyper Fast", true),
    ] {
        d.app.args.playback_continue = goes_on;
        d.app.watch_file(Arc::clone(&long)).expect("the file plays");
        if goes_on {
            // At Hyper Fast a present steps up to four frames: the ones
            // behind the deciding frame go.
            for _ in 0..2 {
                d.key(ch("+"));
            }
            assert_eq!(d.app.clock.target, pace::TIMINGS[4]);
            frames_in(&mut d, 3_000);
        } else {
            walk(&mut d, ended + 41);
        }
        assert!(d.app.end.open, "{name}: the game's end opens the window");
        assert_eq!(d.app.world.runner.frame(), ended, "{name}");
        d.key(named(NamedKey::Escape));
        row(&mut d, name, false);
        // The playback's bit stands beside the decided one, for good.
        ran_out |= !d.app.playing_back();
    }
    assert!(!ran_out, "a decided file ran to its end: {parted:#?}");
    assert!(parted.is_empty(), "{} of 5 rows: {parted:#?}", parted.len());
}

/// **What goes on over a decided game** (item 5656): the graphic tick, the
/// camera, a selection, F10's end window, and its View Playback from frame
/// 0 at the speed's own pace, none of the time stood still owed to it.
#[test]
fn a_decided_game_stands_and_its_window_plays_on() {
    let Some((mut d, live)) = resigned() else {
        return;
    };
    let ended = live[live.len() - 1].0;
    d.key(named(NamedKey::Escape));
    assert!(d.app.modal().is_none());
    let tick = d.app.world.graphic_tick;
    assert_eq!(frames_in(&mut d, 1_500), 0);
    assert!(d.app.world.graphic_tick > tick, "the graphic tick stood");

    let (_, (x, y)) = own_on_screen(&d)[0];
    d.click(MouseButton::Left, x, y);
    assert!(!d.app.input.selection.is_empty(), "a press selects");
    d.app.input.selection.clear();
    let at = d.app.camera;
    d.down(named(NamedKey::ArrowRight));
    frames_in(&mut d, 200);
    d.up(named(NamedKey::ArrowRight));
    assert_ne!(d.app.camera, at, "a held arrow panned nothing");

    d.key(named(NamedKey::F10));
    assert!(d.app.end.open, "F10 opened no end window");
    let (x, y) = endwin::centre(&d, Button::ViewPlayback);
    d.click(MouseButton::Left, x, y);
    assert!(d.app.playing_back() && !d.app.decided());
    assert_eq!(d.app.world.runner.frame(), 0);
    let burst = frames_in(&mut d, 60);
    assert!(burst <= 1, "{burst} frames owed to the playback");
    let pace = frames_in(&mut d, 1_000);
    assert!((14..=15).contains(&pace), "{pace} frames in a second");
    walk(&mut d, 400);
    assert!(d.app.end.open, "the playback's own end");
    assert_eq!(d.app.world.runner.frame(), ended);
}
