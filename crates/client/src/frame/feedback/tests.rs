//! Item 5685 (`docs/CLIENT_INPUT.md` §155.4): the line's state, its place,
//! its box and no war's four texts, each held to `feedback.py`'s cells on
//! run1164 (`pass-1241/runner-3/feedback-1164.txt`).
use super::*;

fn words() -> Option<Words> {
    let install = crate::driven::install()?;
    Some(Words::read(&install, vec!["Mine".to_string()]))
}

fn face() -> Option<PlateFace> {
    let install = crate::driven::install()?;
    let (file, ppem, ascent, height) = FACE;
    Some(PlateFace::load_face(&install, file, ppem, ascent, height).expect("the face"))
}

/// Cells F1 to F4, R1 and R3: 225 ticks and no more; the next line takes
/// the place and the clock; a clear leaves nothing.
#[test]
fn a_line_stands_its_225_ticks() {
    let Some(words) = words() else {
        return;
    };
    let mut f = Feedback {
        words,
        ..Feedback::default()
    };
    let (camp, mine) = (Said::Goes(Underfoot::Tree), Said::Goes(Underfoot::Mountain));
    f.say(&camp, 5218);
    assert_eq!((f.clock, f.duration), (5218, 225));
    let first = f.words.text(&camp).expect("a line");
    for (on, stands) in [(0, true), (1, true), (224, true), (225, true), (226, false)] {
        let want = stands.then_some(first.as_str());
        assert_eq!(f.standing(5218 + on), want, "tick {on}");
    }
    f.say(&mine, 5228);
    let second = f.words.text(&mine).expect("a line");
    assert_ne!(first, second);
    assert_eq!(f.standing(5228 + 225), Some(second.as_str()));
    assert_eq!(f.sounds, [INVALID_ORDER; 2]);
    f.clear();
    assert_eq!((f.standing(5228), f.clock, f.duration), (None, 0, 0));
}

/// Cells F1, F4, F9 and F10, and W1's four: the text's corner, its lines and
/// the box, at 1920, 1024, 1280 and 2560, and one line that wraps. A line is
/// named by its slot; `None` is the runner's own long one, thrice the first.
#[test]
fn the_box_stands_where_the_run_s_quads_do() {
    let (Some(words), Some(face)) = (words(), face()) else {
        return;
    };
    let line = |i: usize| match SLOTS.iter().position(|&s| s == i) {
        Some(0) => words.text(&Said::NoWar(NoWar::Declare)).expect("a line"),
        Some(at) => words.lines[at].clone(),
        None => [words.lines[5].as_str(); 3].join(" "),
    };
    for (slot, width, at, lines, x1, y1) in [
        (695, 1920, (736, 45), 1, 1191, 68),
        (695, 1024, (288, 45), 1, 743, 68),
        (695, 1280, (416, 45), 1, 871, 68),
        (695, 2560, (1056, 45), 1, 1511, 68),
        (0, 1920, (479, 45), 2, 1448, 87),
        (687, 1920, (573, 45), 1, 1354, 68),
        (1217, 1920, (827, 45), 1, 1101, 68),
        (1216, 1920, (774, 45), 1, 1153, 68),
    ] {
        let laid = lay(&face, &line(slot), width).expect("laid");
        let got = (laid.at, laid.lines.len(), laid.span);
        let span = (at.0 - 8, 41, x1, y1);
        assert_eq!(got, (at, lines, span), "slot {slot} at {width}");
    }
}

/// F1's and F9's quads: every one of the nine pieces, where it is laid and
/// its first texel, a tiled one cut into its tiles.
#[test]
fn the_nine_pieces_are_the_run_s_quads() {
    let Some(install) = crate::driven::install() else {
        return;
    };
    let xml = std::fs::read_to_string(install.join("Data/interface.xml")).expect("the xml");
    let scroll = Scroll::parse(&xml).expect("the box");
    type Quad = ((i32, i32, i32, i32), (i32, i32));
    let quads = |span: Span| -> Vec<Quad> {
        let mut v = Vec::new();
        for p in scroll.pieces(span) {
            let (x0, y0, x1, y1) = p.span;
            let (w, h) = (p.crop.2, p.crop.3);
            for y in (y0..y1).step_by(h) {
                for x in (x0..x1).step_by(w) {
                    let size = ((x1 - x).min(w as i32), (y1 - y).min(h as i32));
                    v.push(((x, y, size.0, size.1), (p.crop.0 as i32, p.crop.1 as i32)));
                }
            }
        }
        v.sort();
        v
    };
    // The top, a middle row of `h` and the bottom, as the run prints them.
    let run = |xs: &[(i32, i32, i32)], ys: &[(i32, i32, i32)]| -> Vec<Quad> {
        let mut v: Vec<Quad> = (ys.iter())
            .flat_map(|&(y, h, v)| xs.iter().map(move |&(x, w, u)| ((x, y, w, h), (u, v))))
            .collect();
        v.sort();
        v
    };
    let one = run(
        &[
            (728, 4, 0),
            (732, 138, 5),
            (870, 138, 5),
            (1008, 138, 5),
            (1146, 41, 5),
            (1187, 4, 144),
        ],
        &[(41, 4, 147), (45, 19, 152), (64, 4, 218)],
    );
    assert_eq!(quads((728, 41, 1191, 68)), one, "F1");
    let two = run(
        &[
            (471, 4, 0),
            (475, 138, 5),
            (613, 138, 5),
            (751, 138, 5),
            (889, 138, 5),
            (1027, 138, 5),
            (1165, 138, 5),
            (1303, 138, 5),
            (1441, 3, 5),
            (1444, 4, 144),
        ],
        &[(41, 4, 147), (45, 21, 152), (66, 17, 152), (83, 4, 218)],
    );
    assert_eq!(quads((471, 41, 1448, 87)), two, "F9");
}

/// **`tell_no_war`'s thirteen cells** (W1): the text by the rush rule, the
/// leaders' age and the frame, each read from the install by its slot.
#[test]
fn no_war_says_why_by_the_rush_rule() {
    let Some(install) = crate::driven::install() else {
        return;
    };
    let words = Words::read(&install, Vec::new());
    let all = rondata::help::translated_strings(&install).expect("the words");
    let mut d = crate::driven::Driver::game().expect("the harness game");
    let sim = d.app.world.runner.sim_mut_for_a_test();
    let age = |n: usize| {
        let tree = &sim.tables.tech_tree;
        tree.types[tree.ages[n - 1].expect("an age")].name.clone()
    };
    let until = |n| all[1218].replace("$CLASSICALAGE0", &age(n));
    let declare = all[687].replace("$HOTKEY0", "F9");
    let (one, three, seven) = (until(1), until(3), until(7));
    let (never, timer) = (all[1217].clone(), all[1216].clone());
    // The rule, the minutes it names, every leader's age and the frame.
    for (r, minutes, ages, frame, want) in [
        (0, 0, 6, 4528, &declare),
        (1, 0, 0, 4528, &one),
        (1, 0, 1, 4528, &declare),
        (3, 0, 2, 4528, &three),
        (3, 0, 3, 4528, &declare),
        (7, 0, 6, 4528, &seven),
        (8, 0, 6, 4528, &never),
        (9, 2, 0, 10, &timer),
        (9, 2, 0, 4528, &declare),
        (10, 5, 0, 10, &timer),
        (10, 5, 1, 10, &timer),
        (12, 15, 0, 10, &timer),
        (12, 15, 0, 100_000, &declare),
    ] {
        sim.ai.lobby.rush_rules = r;
        sim.ai.lobby.rush_minutes = minutes;
        for t in &mut sim.tech {
            t.ages = ages;
        }
        sim.frame = frame;
        let got = words.text(&Said::NoWar(NoWar::of(sim)));
        assert_eq!(
            got.as_ref(),
            Some(want),
            "rule {r}, age {ages}, frame {frame}"
        );
    }
}

/// **The line stands on the wall's clock** (`timing.py`): drawn through its
/// 225 ticks of 66 ms under a pause and under a modal window, the sim's
/// frame standing still, and gone a tick later.
#[test]
fn the_line_stands_under_a_pause_and_a_modal_window() {
    let Some(mut d) = crate::driven::Driver::game() else {
        return;
    };
    let drawn = |a: &crate::App| {
        let f = super::super::console_frame(&a.world, 0).expect("the frame");
        !super::super::feedback_layers(&f, &a.world, &a.input, (1920, 1080)).is_empty()
    };
    d.tick(0);
    assert!(!drawn(&d.app), "nothing said");
    let mut ms = 0;
    let mut wait = |d: &mut crate::driven::Driver, ticks: u64| {
        ms += ticks * 66;
        d.tick(ms);
    };
    for modal in [false, true] {
        d.app.input.paused = !modal;
        if modal {
            // The menu: the diplomacy screens are the two a game plays on
            // under (`App::window_stops`).
            d.app.input.menu = true;
        }
        wait(&mut d, 1);
        let (tick, frame) = (d.app.world.graphic_tick, d.app.world.runner.frame());
        d.app.input.feedback.say(&Said::Goes(Underfoot::Tree), tick);
        assert!(drawn(&d.app), "said");
        wait(&mut d, 225);
        assert_eq!(d.app.world.graphic_tick, tick + 225);
        assert!(drawn(&d.app), "its last tick, modal {modal}");
        wait(&mut d, 1);
        assert!(!drawn(&d.app), "a tick past it, modal {modal}");
        assert_eq!(d.app.world.runner.frame(), frame, "the sim stood");
    }
}

/// **What empties it** (cells C1, C3, C4, R1 and R4): a click of either
/// button, an option, a group taken; a pointer's move does not, nor a right
/// click with nothing selected, which never reaches `Console::right_click`
/// (`on_right_up@007cd3c0`, `dragging` 2).
#[test]
fn a_click_and_an_option_empty_the_line() {
    use crate::input::Event;
    use winit::event::MouseButton::{Left, Right};
    let Some(mut d) = crate::driven::Driver::game() else {
        return;
    };
    d.tick(0);
    let mut wrong = Vec::new();
    let mut each = |name: &str, empties: bool, act: &dyn Fn(&mut crate::driven::Driver)| {
        d.app.input.feedback.say(&Said::Goes(Underfoot::Tree), 0);
        act(&mut d);
        if d.app.input.feedback.text.is_empty() != empties {
            wrong.push(format!("{name}: {:?}", d.app.input.feedback.text));
        }
    };
    each("a move", false, &|d| d.move_to(700, 500));
    each("a right click, nothing selected", false, &|d| {
        d.app.input.selection.clear();
        d.click(Right, 700, 500)
    });
    each("a right click", true, &|d| {
        let sim = d.app.world.runner.sim();
        let u = sim.units.iter().find(|u| u.owner == 0).expect("a unit");
        d.app.input.selection = vec![sim::observe::ObjId { who: 0, o: u.index }];
        d.click(Right, 700, 500)
    });
    each("a left click", true, &|d| d.click(Left, 700, 500));
    each("an option", true, &|d| d.app.input(Event::Halt));
    each("a group taken", true, &|d| {
        d.app.input.take(Vec::new(), false)
    });
    each("the common block", true, &|d| d.app.input.exec_no_option());
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// **The instruction line** (item 5718, §32.16): it stands while its own pick
/// does, with no clock, in the feedback line's box, and each empties the
/// other (`add_instructions@007e9850`, `add_feedback@007e9ab0`).
#[test]
fn a_pick_s_instruction_stands_with_it_and_no_longer() {
    use crate::input::{OPTION_DISEMBARK as LAND, OPTION_REPAIR, OPTION_TRANSFER as HOUSE};
    let Some(mut d) = crate::driven::Driver::game() else {
        return;
    };
    d.tick(0);
    let drawn = |a: &crate::App| {
        let f = super::super::console_frame(&a.world, 0).expect("the frame");
        super::super::feedback_layers(&f, &a.world, &a.input, (1920, 1080)).len()
    };
    let camp = Said::Goes(Underfoot::Tree);
    d.app.input.feedback.say(&camp, 0);
    let one = drawn(&d.app);
    assert!(one > 0, "a line");
    for (option, i) in [(HOUSE, 15), (LAND, 16)] {
        d.app.input.picking = Some(option);
        let f = &mut d.app.input.feedback;
        f.instruct(option);
        assert_eq!(f.text, "", "the feedback line goes");
        assert_eq!(f.asked(Some(option)), Some(f.words.lines[i].as_str()));
        for other in [None, Some(OPTION_REPAIR)] {
            assert_eq!(f.asked(other), None, "another pick's");
        }
    }
    assert_eq!(drawn(&d.app), one, "drawn as the feedback line is");
    d.app.input.feedback.say(&camp, 0);
    assert_eq!(d.app.input.feedback.asked(Some(LAND)), None, "said over");
    d.app.input.feedback.instruct(LAND);
    d.app.input.exec_no_option();
    assert_eq!(drawn(&d.app), 0, "the pick gone, the line with it");
}
