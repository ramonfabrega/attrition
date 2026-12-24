//! **A city's queue and its garrison, drawn and pressed** (item 5608,
//! `docs/CLIENT_INPUT.md` §140): run1164's lobby at 1,200 with the orders
//! `panels5605-open.cmd` and `-closed.cmd` give the original, against the
//! two photographs run2939 (the bar open) and run2940 (closed).
use super::grid::{Packet, stood_with};
use super::*;
use rondata::commands::Command;

const SIZE: (i32, i32) = (1920, 1080);
const CAPITAL: i16 = 2000;
const CITIZEN: i32 = 50;
/// The four ordered inside, by the scripts' `@garrison`.
const INSIDE: [i16; 4] = [1, 2, 6, 7];

type Corners = (i32, i32, i32, i32);

/// The scripts' game on 1,200, the capital selected: four of slot 0's
/// Citizens inside it and four queued.
fn city(closed: bool) -> Option<Driver> {
    let packet = Packet {
        run: "1164",
        map: "map-7",
        frame: 1200,
        selected: Some(CAPITAL),
        recording: None,
        strip: 2,
        closed,
    };
    let group = |objects: &[i16]| Command::Group {
        who: 0,
        objects: objects.to_vec(),
    };
    let (ox, whom, queued) = (i32::from(CAPITAL), 0, 2);
    let inside = Command::Garrison { ox, whom, queued };
    let (unit, num) = (CITIZEN, 4);
    let train = Command::QueueUp { unit, num };
    let orders = [
        (700, 0, vec![group(&INSIDE), inside]),
        (1185, 0, vec![group(&[CAPITAL]), train]),
    ];
    let d = stood_with(&packet, &orders)?;
    let sim = d.app.world.runner.sim();
    let b = sim
        .buildings
        .iter()
        .find(|b| b.owner == 0 && b.index == CAPITAL);
    let b = b.expect("the capital");
    let held: Vec<i16> = b.garrison.iter().map(|&u| sim.units[u].index).collect();
    println!("queued {:?} inside {held:?}", b.queue.items);
    assert_eq!((b.queue.items.len(), held.len()), (4, 4));
    Some(d)
}

/// Every button of the two panels, its bounds and `[pixels, within two
/// levels]` of what ours draws against the photograph `name`: `base` is the
/// bar under them, where one stands.
fn against(d: &Driver, name: &str) -> Option<Vec<(String, [usize; 2])>> {
    let photo = frame::tests::photo_named("2026-12-23-item-5605", name)?;
    let (world, input) = (&d.app.world, &d.app.input);
    let (over, at) = frame::buttons::compose(world, input, SIZE).expect("it composes");
    let mut v = Vec::new();
    let mut row = |what: String, t: &selection::Texels, at, r: Corners| {
        let (n, near) = frame::tests::within_two(&photo, t, at, &[r]);
        println!("{name} {what} {r:?}: {near} of {n}");
        v.push((what, [n, near]));
    };
    for b in frame::buttons::laid(world, input, SIZE) {
        let r = b.rect;
        let r = (r.x, r.y, r.x + r.w, r.y + r.h);
        row(format!("{:?}", b.act), &over, at, r);
    }
    if !input.bar_closed {
        let art = frame::console_frame(world, 0).expect("the art");
        let panel = frame::selected_panel(world, &input.selection);
        let (t, at) = art.right_side(SIZE, panel).expect("it composes");
        row("the line".into(), &t, at, (791, 939, 949, 954));
        row("the bar".into(), &t, at, (791, 994, 931, 1007));
    } else {
        row("the bar".into(), &over, at, (419, 1067, 554, 1076));
    }
    Some(v)
}

/// The open bar's, whole.
#[test]
fn a_city_s_queue_and_garrison_are_the_photograph_s() {
    for (closed, name) in [(false, "run2939-1200"), (true, "run2940-1200")] {
        let Some(d) = city(closed) else {
            return;
        };
        let Some(v) = against(&d, name) else {
            return;
        };
        let apart: Vec<_> = v.iter().filter(|(_, [n, near])| n != near).collect();
        assert_eq!(
            (v.len(), apart),
            (if closed { 10 } else { 11 }, vec![]),
            "{name}"
        );
    }
}

/// **Every button takes its click**, under either bar: the cancel of each
/// slot queued, the infinite queue's mask, and each of the four out.
#[test]
fn a_city_s_queue_and_garrison_are_pressed() {
    for closed in [false, true] {
        let Some(mut d) = city(closed) else {
            return;
        };
        let laid = frame::buttons::laid(&d.app.world, &d.app.input, SIZE);
        assert_eq!(laid.len(), 9);
        if !closed {
            // The scripts' cells are these, but for the infinite queue's.
            let scene = d.app.world.runner.scene(Some(0));
            let mut ours: Vec<_> = laid.iter().map(|b| b.act.cell(b.rect)).collect();
            ours.remove(4);
            assert_eq!(input::tests::panel_cells(&d.app.input, &scene), ours);
        }
        for (i, b) in laid.iter().enumerate() {
            let (x, y) = b.rect.centre();
            assert_eq!(d.app.hit_test((x, y)), MouseWindow::Button(b.rect));
            let had = d.app.minted.len();
            d.click(MouseButton::Right, x, y);
            assert_eq!(d.app.minted.len(), had, "no type's button here");
            d.click(MouseButton::Left, x, y);
            let [(_, 0, cmds)] = &d.app.minted[had..] else {
                panic!("{i}: {:?}", &d.app.minted[had..]);
            };
            match (i, cmds.last()) {
                (0..4, Some(Command::Unqueue { o, unit, .. })) => {
                    assert_eq!((*o, *unit), (2000, i as i32));
                }
                (4, Some(Command::Buildmask { mask: 0x40, set: 1 })) => {}
                (5.., Some(Command::ComeOut { who: 0, o, .. })) => {
                    // The chain's order, which is not the order's own.
                    assert_eq!(*o, [1, 7, 2, 6][i - 5]);
                }
                other => panic!("{other:?}"),
            }
        }
    }
}
