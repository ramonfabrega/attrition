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
    let b = sim.buildings.iter().find(|b| b.owner == 0 && b.index == CAPITAL);
    let b = b.expect("the capital");
    let held: Vec<i16> = b.garrison.iter().map(|&u| sim.units[u].index).collect();
    println!("queued {:?} inside {held:?}", b.queue.items);
    assert_eq!((b.queue.items.len(), held.len()), (4, 4));
    Some(d)
}

/// The areas on the screen, by the bar: the queue's buttons and its line,
/// then the garrison's four. A closed bar's stand over the world, so each
/// of its rectangles is a button's or the line's own.
const OPEN: [(&str, Corners); 2] = [
    ("the queue", (791, 939, 949, 1041)),
    ("the garrison", (953, 917, 1159, 947)),
];

/// `[pixels, within two levels]` of ours over each of `rects` against the
/// photograph `name`.
fn against(d: &Driver, name: &str, rects: &[(&str, Corners)]) -> Option<Vec<[usize; 2]>> {
    let photo = frame::tests::photo_named("2026-12-23-item-5605", name)?;
    let art = frame::console_frame(&d.app.world, 0).expect("the art");
    let panel = frame::selected_panel(&d.app.world, &d.app.input.selection);
    let (t, at) = art.right_side(SIZE, panel).expect("it composes");
    let mut v = Vec::new();
    for (what, r) in rects {
        let (n, near) = frame::tests::within_two(&photo, &t, at, &[*r]);
        println!("{name} {what}: {near} of {n}");
        v.push([n, near]);
    }
    Some(v)
}

#[test]
fn a_city_s_queue_and_garrison_are_the_photograph_s() {
    let Some(d) = city(false) else {
        return;
    };
    if let Some(v) = against(&d, "run2939-1200", &OPEN) {
        assert!(v.iter().all(|[n, near]| n == near), "{v:?}");
    }
}
