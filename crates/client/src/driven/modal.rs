//! **A solo game under a modal window** (item 5575, `docs/CLIENT_INPUT.md`
//! §129): which windows stop the clock, what a window's close owes, and
//! whose lines write the chat box's result.
use super::*;

/// The harness game under `--cheat-keys`, a second in, no frame owed.
fn game() -> Option<Driver> {
    let mut d = Driver::game_with(&["--cheat-keys"])?;
    d.tick(0);
    frames_in(&mut d, 1_000);
    Some(d)
}

fn frame(d: &Driver) -> i64 {
    d.app.world.runner.frame()
}

/// The frames `ms` of presents 10 ms apart step.
fn frames_in(d: &mut Driver, ms: u64) -> i64 {
    let (from, at) = (frame(d), d.app.bare.map_or(0, |b| b.ms));
    for k in 1..=ms / 10 {
        d.tick(at + 10 * k);
    }
    frame(d) - from
}

/// A city of the console's own selected, and its rename asked.
fn rename(d: &mut Driver) {
    let scene = d.app.world.runner.scene(Some(d.app.input.player));
    let city = scene
        .buildings
        .iter()
        .find(|b| b.owner == d.app.input.player && b.active && b.in_city)
        .expect("the harness game has a city")
        .id;
    d.app.input.selection = vec![city];
    d.app.input.building = true;
    d.app.input(input::Event::Rename);
    assert!(d.app.input.renaming.is_some(), "no rename box");
}

/// **A modal window stops a solo game's clock; the two diplomacy screens do
/// not** (§129.1). `Game::loop@00591570` :34 to :41 steps nothing with
/// `Window::modal` set, but in the options' two diplomacy modes: the rows
/// are `pass-1234/reader-d/loop_modal.py`'s on run1164's packet. A line in
/// a screen is the screen's own box, so the mode stands; the `~` console is
/// a key capture and no modal window. **Red first**: the first five rows
/// stepped 15 frames each.
#[test]
fn a_modal_window_stops_a_solo_game_and_a_diplomacy_screen_does_not() {
    let rows: [(&str, bool); 11] = [
        ("the menu", false),
        ("the chat line", false),
        ("the question", false),
        ("the rename box", false),
        ("the end window", false),
        ("the overview", true),
        ("the negotiation", true),
        ("a line in the overview", true),
        ("a line in the negotiation", true),
        ("the console", true),
        ("none", true),
    ];
    let mut parted = Vec::new();
    for (window, plays) in rows {
        let Some(mut d) = game() else {
            return;
        };
        d.app.input.selection.clear();
        match window {
            "the menu" => d.key(named(NamedKey::F10)),
            "the chat line" => d.key(named(NamedKey::Enter)),
            "the question" => d.ctrl_q(),
            "the rename box" => rename(&mut d),
            "the end window" => d.app.world.runner.sim_mut_for_a_test().resign(0),
            "the overview" => d.key(named(NamedKey::F9)),
            "the negotiation" => d.app.diplomacy.negotiate(1),
            "a line in the overview" => {
                d.key(named(NamedKey::F9));
                d.key(named(NamedKey::Enter));
            }
            "a line in the negotiation" => {
                d.app.diplomacy.negotiate(1);
                d.key(named(NamedKey::Enter));
            }
            "the console" => d.key(ch("~")),
            _ => {}
        }
        if window == "the end window" {
            // The present that sees the game over opens it.
            d.tick(1_001);
            assert!(d.app.end.open);
        }
        let modal = d.app.modal().is_some();
        assert_eq!(modal, !matches!(window, "the console" | "none"), "{window}");
        let stepped = frames_in(&mut d, 1_000);
        // A second at Normal is 14 or 15 frames of 67 ms.
        if (stepped > 0) != plays || plays && !(14..=15).contains(&stepped) {
            parted.push(format!("{window}: {stepped} frames"));
        }
    }
    assert!(
        parted.is_empty(),
        "{} of {} rows part: {parted:#?}",
        parted.len(),
        rows.len()
    );
}

/// **What a window's close owes** (§129.2, a reading): nothing on a
/// window's path writes `TurnControl::frame_base_time`, so
/// `check_new_frame_solo@00956320` finds the frames of a short window due
/// and steps them, and past `target_frame_time + 2000` rebases and owes
/// none. A pause owes none however short (`process_pause@00956990`).
#[test]
fn a_short_window_s_frames_are_stepped_at_its_close_and_a_long_one_s_are_not() {
    for (open, key, owed) in [
        (1_000, NamedKey::F10, 15..=17),
        (5_000, NamedKey::F10, 0..=2),
        (1_000, NamedKey::Pause, 0..=2),
    ] {
        let Some(mut d) = game() else {
            return;
        };
        d.app.input.selection.clear();
        d.key(named(key));
        assert!(d.app.input.menu || d.app.input.paused, "{key:?}");
        assert_eq!(frames_in(&mut d, open), 0, "{key:?} for {open} ms");
        let shut = if key == NamedKey::F10 {
            NamedKey::Escape
        } else {
            key
        };
        d.key(named(shut));
        assert!(!d.app.input.menu && !d.app.input.paused, "{key:?}");
        // The window's second and these 100 ms are 16.4 frames of 67 ms.
        let stepped = frames_in(&mut d, 100);
        assert!(owed.contains(&stepped), "{key:?} {open} ms: {stepped}");
        // And the pace is the speed's again.
        let after = frames_in(&mut d, 1_000);
        assert!((14..=15).contains(&after), "{key:?} {open} ms: {after}");
    }
}

/// **The end window's release answers ctrl Q's question yes** (§129.3,
/// F38): `Popup::on_modal_end@007c13f0`'s case 4 closes alone under
/// `result` < 0, which Escape writes, and else calls `issue_quit`; `init`
/// leaves 0 (`pass-1234/reader-d/quit_release.py`, run1164's packet, live
/// and decided). **Red first**: the end window stood.
#[test]
fn the_question_the_end_window_releases_quits() {
    for answered_no in [false, true] {
        let Some(mut d) = game() else {
            return;
        };
        d.ctrl_q();
        assert!(d.app.input.quitting, "ctrl Q asked nothing");
        if answered_no {
            d.key(named(NamedKey::Escape));
        }
        d.app.world.runner.sim_mut_for_a_test().resign(0);
        d.tick(1_100);
        assert!(!d.app.input.quitting);
        assert_eq!(
            (d.app.page.is_some(), d.app.playing, d.app.end.open),
            (!answered_no, answered_no, answered_no),
            "answered no: {answered_no}"
        );
    }
}

/// **`ChatBox::result` is the chat box's alone** (§129.4, F41): the
/// writers are `ChatBox::on_key_click@0093d760` and one site of
/// `Options::exec@007188c0`; `IFaceDiploBase::on_key_click@008017f0` holds
/// none (read). A line shut in a screen by each key, on each result the
/// chat box left, then a chat line held as the game ends: it is sent on 0.
/// **Red first**: the six rows whose two keys differ, none counting as
/// Enter.
#[test]
fn a_diplomacy_screen_s_line_leaves_the_chat_box_s_result() {
    use rondata::commands::Command;
    let mut parted = Vec::new();
    for screen in ["the overview", "the negotiation"] {
        for (chat, theirs) in [
            (None, NamedKey::Escape),
            (None, NamedKey::Enter),
            (Some(NamedKey::Enter), NamedKey::Escape),
            (Some(NamedKey::Escape), NamedKey::Enter),
            (Some(NamedKey::Escape), NamedKey::Escape),
        ] {
            let Some(mut d) = game() else {
                return;
            };
            let line = |d: &mut Driver, close: Option<NamedKey>| {
                for k in [named(NamedKey::Enter), ch("h"), ch("i")] {
                    d.key(k);
                }
                assert_eq!(d.app.input.line.as_deref(), Some("hi"));
                if let Some(k) = close {
                    d.key(named(k));
                    assert!(d.app.input.line.is_none());
                }
            };
            if chat.is_some() {
                line(&mut d, chat);
            }
            match screen {
                "the overview" => d.app.diplomacy.open(),
                _ => d.app.diplomacy.negotiate(1),
            }
            line(&mut d, Some(theirs));
            d.app.diplomacy.close();
            line(&mut d, None);
            (d.app.issued, d.app.minted) = (Vec::new(), Vec::new());
            d.app.world.runner.sim_mut_for_a_test().resign(0);
            d.tick(1_100);
            assert!(d.app.end.open && d.app.input.line.is_none());
            let cmds = d.app.issued.iter().flat_map(|(_, _, cmds)| cmds);
            let sent = cmds.filter(|c| matches!(c, Command::Chat { .. })).count();
            let want = usize::from(chat != Some(NamedKey::Escape));
            if sent != want {
                parted.push(format!("{screen}, {chat:?} then {theirs:?}: {sent}"));
            }
        }
    }
    assert!(
        parted.is_empty(),
        "{} of 10 rows part: {parted:#?}",
        parted.len()
    );
}
