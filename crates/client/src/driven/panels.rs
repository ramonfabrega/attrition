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
        if std::env::var_os("RON_RES_APART").is_some() && near < n {
            for y in r.1..r.3 {
                let of = |x: i32| {
                    let i = (y as usize * photo.width + x as usize) * 4;
                    let o = frame::texel_of(t, at, x, y).expect("in the box");
                    format!("{:02x}/{:02x} ", o[1], photo.rgba[i + 1])
                };
                println!(
                    "{y} {}",
                    (r.0..r.2.min(r.0 + 30)).map(of).collect::<String>()
                );
            }
        }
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

/// The open bar's `Creating Citizen 9%`: `[pixels, within two levels]`. The
/// 136 that part are the glyphs' edges, up to 31 levels off and in register, as
/// the market's headings are (`RUN2924_MARKET`).
const LINE: [usize; 2] = [2370, 2234];

/// **Every button of both bars is the photograph's, whole**, and the
/// progress bar under the line. A closed bar's line stands over the world's
/// ground and is not compared.
#[test]
fn a_city_s_queue_and_garrison_are_the_photograph_s() {
    let mut all = Vec::new();
    for (closed, name) in [(false, "run2939-1200"), (true, "run2940-1200")] {
        let Some(d) = city(closed) else {
            return;
        };
        let Some(v) = against(&d, name) else {
            return;
        };
        assert_eq!(v.len(), if closed { 10 } else { 11 }, "{name}");
        all.extend(v.into_iter().map(|v| (name, v)));
    }
    all.retain(|(_, (_, [n, near]))| n != near);
    assert_eq!(all, vec![("run2939-1200", ("the line".into(), LINE))]);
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

/// **A crowd is a button a type** (§140.2): 120 inside the capital, of two
/// types. A left click brings out the first of the type, and a right one
/// each of it in one package; the count is the button's number.
#[test]
fn a_crowd_s_buttons_are_its_types() {
    let Some(mut d) = city(false) else {
        return;
    };
    let sim = d.app.world.runner.sim_mut_for_a_test();
    let own = |b: &sim::cities::building::Building| b.owner == 0 && b.index == CAPITAL;
    let at = sim.buildings.iter().position(own).expect("the capital");
    let four = sim.buildings[at].garrison.clone();
    sim.units[four[2]].type_index = CITIZEN + 1;
    sim.buildings[at].garrison = four.iter().copied().cycle().take(120).collect();
    let numbers = |d: &Driver| -> Vec<_> {
        let v = frame::buttons::laid(&d.app.world, &d.app.input, SIZE);
        v[5..].iter().map(|b| (b.number, b.rect)).collect()
    };
    d.app.input.prefs.prefs &= !0x20000;
    assert_eq!(numbers(&d).len(), 120, "each its own, divided");
    d.app.input.prefs.prefs |= 0x20000;
    let v = numbers(&d);
    assert_eq!((v.len(), v[0].0, v[1].0), (2, 90, 30));
    let inside = |cmds: &[Command]| -> Vec<i32> {
        let who = |c: &Command| match c {
            Command::ComeOut { o, .. } => *o,
            c => panic!("{c:?}"),
        };
        cmds.iter().map(who).collect()
    };
    let (x, y) = v[1].1.centre();
    d.click(MouseButton::Left, x, y);
    d.click(MouseButton::Right, x, y);
    let [(_, 0, one), (_, 0, each)] = &d.app.minted[..] else {
        panic!("{:?}", d.app.minted);
    };
    assert_eq!((inside(one), inside(each)), (vec![2], vec![2; 30]));
}

/// The capital's chain, for a test to pose.
fn chain(d: &mut Driver) -> (&mut sim::Sim, Vec<usize>) {
    let sim = d.app.world.runner.sim_mut_for_a_test();
    let own = |b: &&sim::cities::building::Building| b.owner == 0 && b.index == CAPITAL;
    let four = sim.buildings.iter().find(own).expect("the capital");
    let four = four.garrison.clone();
    (sim, four)
}

/// Each garrison button left clicked in turn: the `who` and the `o` of the
/// `come_out` it sent, or none.
fn clicked_out(d: &mut Driver) -> Vec<Option<(i32, i32)>> {
    let laid = frame::buttons::laid(&d.app.world, &d.app.input, SIZE);
    let out = |b: &&frame::buttons::Button| matches!(b.act, frame::buttons::Act::Out(..));
    let mut sent = Vec::new();
    for b in laid.iter().filter(out) {
        let had = d.app.minted.len();
        let (x, y) = b.rect.centre();
        d.click(MouseButton::Left, x, y);
        sent.push(match &d.app.minted[had..] {
            [] => None,
            [(_, 0, cmds)] => match cmds[..] {
                [Command::ComeOut { who, o, .. }] => Some((who, o)),
                _ => panic!("{cmds:?}"),
            },
            many => panic!("{many:?}"),
        });
    }
    sent
}

/// **A plane's button is dead to the left click** (item 5619,
/// `on_button_clicked@00805f30`): a Biplane, a Bomber and an ICBM send
/// nothing and a Helicopter its `come_out`, as the original's do.
#[test]
fn a_plane_s_button_sends_nothing() {
    let Some(mut d) = city(false) else {
        return;
    };
    let (sim, four) = chain(&mut d);
    for (u, ty) in four.iter().zip([0x11f, 0x130, 0x136, 0x13c]) {
        sim.units[*u].type_index = ty;
        sim.units[*u].ty = Some((ty - rondata::load::BASE_UNITTYPES) as usize);
    }
    assert_eq!(clicked_out(&mut d), [None, None, Some((0, 2)), None]);
}

/// **A divided cell's picture is the half-size sheet's** (item 5619): the
/// Citizen's there is his whole one halved, and 120 inside draw it.
#[test]
fn a_divided_cell_s_picture_is_the_small_sheet_s() {
    let Some(mut d) = city(false) else {
        return;
    };
    let art = frame::console_frame(&d.app.world, 0).expect("the art");
    let slot = art.slot_art.as_ref().expect("the slots");
    let record = (CITIZEN - rondata::load::BASE_UNITTYPES) as usize;
    let (whole, w, _) = slot.unit(record, 0).expect("whole");
    let (half, h) = slot.unit_small(record, 0).expect("half");
    let at = |i: &render::tga::Image, x: usize, y: usize| i32::from(i.rgba[(y * i.width + x) * 4]);
    // The mean level apart, the small cell set `off` cells to the side.
    let apart = |off: usize| {
        let mut sum = 0;
        for (x, y) in (0..h.2).flat_map(|x| (0..h.3).map(move |y| (x, y))) {
            let (u, v) = (w.0 + 2 * x, w.1 + 2 * y);
            let four = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(a, b)| at(whole, u + a, v + b));
            sum += (four.iter().sum::<i32>() / 4 - at(half, h.0 + off * 31 + x, h.1 + y)).abs();
        }
        sum / (h.2 * h.3) as i32
    };
    println!("apart {} and the next cell {}", apart(0), apart(1));
    assert!(apart(0) < 30 && apart(1) > 60);

    let (sim, four) = chain(&mut d);
    let own = |b: &sim::cities::building::Building| b.owner == 0 && b.index == CAPITAL;
    let b = sim.buildings.iter().position(own).expect("the capital");
    sim.buildings[b].garrison = four.iter().copied().cycle().take(120).collect();
    d.app.input.prefs.prefs &= !0x20000;
    let laid = frame::buttons::laid(&d.app.world, &d.app.input, SIZE);
    let r = laid.last().expect("a button").rect;
    assert_eq!((laid.len() - 5, r.w, r.h), (120, 25, 15));
    let (t, at) = frame::buttons::compose(&d.app.world, &d.app.input, SIZE).expect("composed");
    let art = frame::console_frame(&d.app.world, 0).expect("the art");
    let slot = art.slot_art.as_ref().expect("the slots");
    let (page, cell) = slot.unit_small(record, 2).expect("half");
    let mut want = selection::Texels {
        w: t.w,
        h: t.h,
        rgba: vec![0; t.rgba.len()],
    };
    let span = (r.x, r.y, r.x + r.w, r.y + r.h);
    let look = frame::selected::Look {
        dark: false,
        small: true,
    };
    let (face, over) = (Some((page, cell)), slot.overlay(false));
    let bar = Some((1, 1));
    frame::selected::object_button_as(look, &mut want, at, span, face, None, over, bar, None);
    let of = |t: &selection::Texels| -> Vec<_> {
        let rows = span.1..span.3;
        rows.flat_map(|y| (span.0..span.2).map(move |x| (x, y)))
            .map(|(x, y)| frame::texel_of(t, at, x, y))
            .collect()
    };
    assert_eq!(of(&t), of(&want));
}

/// **An ally's unit inside has its button** (item 5619,
/// `update_visibility@00806170`), in the chain's place, and its click its
/// own owner's number. In a building not the seat's, an ally's or one it
/// sees into, the seat's own unit's button alone is live.
#[test]
fn an_ally_s_unit_inside_has_its_button() {
    let Some(mut d) = city(false) else {
        return;
    };
    let (sim, four) = chain(&mut d);
    sim.units[four[1]].owner = 1;
    assert_eq!(
        clicked_out(&mut d),
        [Some((0, 1)), Some((1, 7)), Some((0, 2)), Some((0, 6))]
    );
    let (sim, _) = chain(&mut d);
    let theirs = |b: &&mut sim::cities::building::Building| b.owner == 1 && b.alive && b.active;
    let b = sim.buildings.iter_mut().find(theirs).expect("theirs");
    b.garrison = four.clone();
    b.infiltrated |= 1;
    let id = sim::observe::ObjId { who: 1, o: b.index };
    d.app.input.selection = vec![id];
    d.app.input.building = true;
    let v = frame::buttons::laid(&d.app.world, &d.app.input, SIZE);
    assert_eq!(v.len(), 4, "the garrison's alone");
    assert_eq!(
        clicked_out(&mut d),
        [Some((0, 1)), None, Some((0, 2)), Some((0, 6))]
    );
    // With no unit of the seat's, every button is dark.
    let sim = chain(&mut d).0;
    for u in four {
        sim.units[u].owner = 1;
    }
    assert_eq!(clicked_out(&mut d), [None; 4]);
}

/// The window's own picture holds them, under either bar.
#[test]
fn the_window_draws_a_city_s_queue_and_garrison() {
    for closed in [false, true] {
        let Some(mut d) = city(closed) else {
            return;
        };
        let size = (SIZE.0 as u32, SIZE.1 as u32);
        let want = frame::button_layers(&d.app.world, &d.app.input, SIZE);
        assert!(!want.is_empty());
        // The harness's map holds no pixels to draw.
        d.app.world.minimap = None;
        let input = d.app.input.clone();
        let camera = d.app.camera;
        let built = window::scene::build(&mut d.app.world, &camera, size, 0.0, Some(&input));
        for l in &want {
            let same = |s: &&gpu::ScreenLayer| s.pos == l.pos && s.col == l.col;
            assert_eq!(
                built.screen_layers().iter().filter(same).count(),
                1,
                "closed {closed}"
            );
        }
    }
}

/// A Library's `TypeIndex`.
const LIBRARY: i32 = 0x1b3;

fn capital(d: &mut Driver) -> &mut sim::cities::building::Building {
    let sim = d.app.world.runner.sim_mut_for_a_test();
    let own = |b: &&mut sim::cities::building::Building| b.owner == 0 && b.index == CAPITAL;
    sim.buildings.iter_mut().find(own).expect("the capital")
}

/// **A caster's button in the original** (`docs/CLIENT_INPUT.md` §145.3, the
/// three packets' own units): its type, the spell, `spell_time`, the
/// button's `t`, `percent_done` in hundred-thousandths and the line.
type Caster = (i32, i32, i16, i32, i64, &'static str);
const CASTERS: [Caster; 3] = [
    (61, 0x290, 25, 0x28c, 16_892, "Deploying "),
    (317, 0x292, 0, 0x28c, 0, "Deploying "),
    (265, 0x28b, 2, 0x28b, 2_500, "Packing "),
];

/// **The progress button under a unit at a cast** (item 5643, §145.3): the
/// packets' three posed on a unit of the seat's, their picture and no hit
/// bar, their percent, and a press that sends the unit's `group` and
/// `stop_spell`; a spell that is neither pack nor unpack its own; none for a
/// decoy, a rival's, or behind a move.
#[test]
fn a_caster_s_button_stands_and_stops_the_spell() {
    use sim::orders::{Body, CastOrder, Order, QueuePos};
    const CASTER: i16 = 3;
    for (closed, (x, y)) in [(false, (794, 954)), (true, (354, 1042))] {
        let Some(mut d) = city(closed) else {
            return;
        };
        let sim = d.app.world.runner.sim();
        let mut own = sim.units.iter();
        let own = own.position(|u| u.alive() && u.owner == 0 && u.index == CASTER);
        let own = own.expect("the caster");
        let id = sim::observe::ObjId { who: 0, o: CASTER };
        (d.app.input.selection, d.app.input.building) = (vec![id], false);
        let pose = |d: &mut Driver, ty: i32, spell: i32, time: i16| {
            let u = &mut d.app.world.runner.sim_mut_for_a_test().units[own];
            u.ty = usize::try_from(ty - rondata::load::BASE_UNITTYPES).ok();
            (u.type_index, u.spell_time) = (ty, time);
            let (paid, target, at) = (true, None, sim::Pos { x: -1, y: -1 });
            let body = Body::Cast(CastOrder {
                spell,
                paid,
                target,
                at,
            });
            u.orders.clear();
            u.orders.push_back(Order { flags: 0, body });
        };
        let stands = |d: &Driver| {
            let v = frame::buttons::laid(&d.app.world, &d.app.input, SIZE);
            v.iter().map(|b| b.rect).collect::<Vec<_>>()
        };
        let line = |d: &Driver| {
            let p = frame::selected_panel(&d.app.world, &d.app.input.selection);
            p.and_then(|p| p.progress)
        };
        let rect = hud::Rect { x, y, w: 61, h: 39 };
        for (k, (ty, spell, time, t, percent, verb)) in CASTERS.into_iter().enumerate() {
            pose(&mut d, ty, spell, time);
            assert_eq!(stands(&d), [rect], "{ty} at {spell:#x}, closed {closed}");
            let p = line(&d).expect("its line");
            println!("{ty} at {spell:#x}: {} of {}, {}", p.done, p.of, p.line);
            assert_eq!((p.done * 200_000 / p.of + 1) / 2, percent, "{ty}");
            assert!(p.line.starts_with(verb), "{}", p.line);
            assert_eq!(hit_bar(&d, rect), None);
            // The picture is `t`'s, as `t` itself cast wears it.
            let drawn = |d: &Driver| {
                let (px, o) =
                    frame::buttons::compose(&d.app.world, &d.app.input, SIZE).expect("drawn");
                let row = |k: i32| {
                    let i = ((y - o.1 + k) as usize * px.w + (x - o.0) as usize) * 4;
                    px.rgba[i..i + 61 * 4].to_vec()
                };
                (0..39).flat_map(row).collect::<Vec<u8>>()
            };
            let had = drawn(&d);
            pose(&mut d, ty, t, time);
            assert!(had == drawn(&d), "{ty}'s picture is {t:#x}'s");
            let other = if t == 0x28b { 0x28c } else { 0x28b };
            pose(&mut d, ty, other, time);
            assert!(had != drawn(&d), "and not {other:#x}'s");
            pose(&mut d, ty, spell, time);

            let (cx, cy) = rect.centre();
            assert_eq!(d.app.hit_test((cx, cy)), MouseWindow::Button(rect));
            let minted = d.app.minted.len();
            d.click(MouseButton::Left, cx, cy);
            let [(_, 0, cmds)] = &d.app.minted[minted..] else {
                panic!("{ty}: {:?}", &d.app.minted[minted..]);
            };
            // The second press repeats the group, which goes empty.
            let objects = if k == 0 { vec![CASTER] } else { Vec::new() };
            let group = Command::Group { who: 0, objects };
            assert_eq!(cmds, &[group, Command::StopSpell], "{ty}");
        }
        // Neither a pack nor an unpack: the spell itself, by its own name.
        pose(&mut d, CITIZEN, sim::orders::spell::TO_ARMS, 1);
        assert_eq!(stands(&d), [rect]);
        println!("0x294: {}", line(&d).expect("its line").line);
        // A rival's at the same has none, nor a decoy, nor a unit with a
        // move before it.
        let sim = d.app.world.runner.sim_mut_for_a_test();
        let orders = sim.units[own].orders.clone();
        let rival = sim.units.iter_mut().find(|u| u.alive() && u.owner == 1);
        let rival = rival.expect("a rival's unit");
        rival.orders = orders;
        let o = rival.index;
        d.app.input.selection = vec![sim::observe::ObjId { who: 1, o }];
        assert_eq!((stands(&d), line(&d)), (vec![], None), "a rival's");
        d.app.input.selection = vec![id];
        let decoy = |d: &mut Driver, is: bool| {
            d.app.world.runner.sim_mut_for_a_test().units[own].decoy = is;
        };
        decoy(&mut d, true);
        assert_eq!((stands(&d), line(&d)), (vec![], None), "a decoy");
        decoy(&mut d, false);
        let sim = d.app.world.runner.sim_mut_for_a_test();
        let to = sim.buildings[0].pos;
        sim.add_move_order(
            own,
            to,
            sim::orders::MoveKind::MoveTo,
            QueuePos::First,
            false,
        );
        assert_eq!((stands(&d), line(&d)), (vec![], None), "on its way");
    }
}

fn record(ti: i32) -> Option<usize> {
    usize::try_from(ti - rondata::load::BASE_BUILDTYPES).ok()
}

/// **A Library has no infinite button** (item 5618,
/// `IFaceSelected::update_queue@00824200`): the reader's five types, each run
/// in the original with a queue, and the Library alone without.
#[test]
fn a_library_has_no_infinite_button() {
    for closed in [false, true] {
        let Some(mut d) = city(closed) else {
            return;
        };
        let own = capital(&mut d).ty;
        let mut has = |ty: Option<usize>| {
            capital(&mut d).ty = ty;
            let v = frame::buttons::laid(&d.app.world, &d.app.input, SIZE);
            v.iter()
                .any(|b| b.act.cell(b.rect).event() == Some(input::Event::Infinite))
        };
        let of = [own, record(0x1b4), record(0x1ab), record(0x1a4)];
        assert_eq!(of.map(&mut has), [true; 4]);
        assert!(!has(record(LIBRARY)), "a Library, closed {closed}");
    }
}

/// A Farm's `TypeIndex`.
const FARM: i32 = 0x1a1;

/// **The progress line's verb** (item 5618, `update_progress@00824d20`): the
/// reader's rows, each written by the original for that head: `Creating` for
/// a unit type the leader has, `Researching` for one not had, a building's
/// and a technology's, and a disband's bare name.
#[test]
fn the_progress_line_s_verb_is_the_original_s() {
    use rondata::load::{BASE_BUILDTYPES, BASE_TECHTYPES, BASE_UNITTYPES};
    let Some(mut d) = city(false) else {
        return;
    };
    let names = &d.app.world.names;
    let tree = |table: &[usize], ti: i32, base: i32| table[(ti - base) as usize];
    let of = [
        (
            tree(&names.unit_tree, 0x32, BASE_UNITTYPES),
            "Creating Citizen ",
        ),
        (
            tree(&names.unit_tree, 0x35, BASE_UNITTYPES),
            "Researching Scholar ",
        ),
        (
            tree(&names.unit_tree, 0x36, BASE_UNITTYPES),
            "Researching General ",
        ),
        (
            tree(&names.build_tree, FARM, BASE_BUILDTYPES),
            "Researching Farm ",
        ),
        (
            tree(&names.tech_tree, 0x220, BASE_TECHTYPES),
            "Researching Classical Age ",
        ),
    ];
    let line = |d: &Driver| {
        let p = frame::selected_panel(&d.app.world, &d.app.input.selection);
        p.and_then(|p| p.progress)
            .map(|p| p.line)
            .unwrap_or_default()
    };
    for (t, want) in of {
        capital(&mut d).queue.items[0].tech = Some(t);
        let got = line(&d);
        assert!(got.starts_with(want), "{got:?} for {want:?}");
    }
    capital(&mut d).queue.items[0].disband = true;
    let got = line(&d);
    assert!(got.starts_with("Raze "), "{got:?}");
}

/// **The Library's age note is dropped beside a second entry** (item 5618,
/// `IFaceSelected::on_redraw@00826420`, run: `draw_text` with none queued and
/// with one, and not with two, one type or two).
#[test]
fn the_age_note_stands_beside_one_entry_and_not_two() {
    let Some(mut d) = city(false) else {
        return;
    };
    capital(&mut d).ty = record(LIBRARY);
    let sim = d.app.world.runner.sim_mut_for_a_test();
    sim.economy.ledgers[0].bucket.fill(1_000_000);
    // The lobby stands at its ending age: back before the first, its
    // prerequisites and its quota held.
    let tree = sim.tables.tech_tree.clone();
    let age = tree.ages[0].expect("Classical");
    sim.tech[0].ages = 0;
    sim.tech[0].tech[age] = false;
    for i in 0..tree.num_preq(age) {
        if let sim::tech::Preq::Of(q) = tree.get_preq(&sim.tables.setup, None, age, i) {
            sim.tech[0].tech[q] = true;
        }
    }
    sim.tech[0].epochs = tree.techs_per_age(&sim.tables.setup, &sim.tech[0], age);
    assert_ne!(sim.type_affordable(0, age, true), 0, "it can be paid");
    assert!(!sim.researching(0, age));
    assert!(!tree.has_tech(&sim.tables.setup, &sim.tech[0], age));
    assert_ne!(sim.type_avail(0, age), 0, "it can be had");
    let mut blinks = |n: usize| {
        capital(&mut d).queue.items.truncate(n);
        (0..256).any(|tick| {
            d.app.world.graphic_tick = tick;
            let p = frame::selected_panel(&d.app.world, &d.app.input.selection);
            p.is_some_and(|p| p.note.is_some())
        })
    };
    assert_eq!([4, 2, 1, 0].map(&mut blinks), [false, false, true, true]);
}

const BLACK: [u8; 3] = [0, 0, 0];
const GREEN: [u8; 3] = [0, 255, 0];

/// The hit bar on the button at `r` as it is drawn, its back's corner and its
/// first pixel: (3, 31) and (4, 32) of the button, 55 by 5 and 53 by 3 whole
/// (`IFaceButton::on_redraw@007fc730`, run). `None` where the back is not
/// black from end to end.
fn hit_bar(d: &Driver, r: hud::Rect) -> Option<[[u8; 3]; 2]> {
    let (t, o) = frame::buttons::compose(&d.app.world, &d.app.input, SIZE).expect("it is drawn");
    let at = |x: i32, y: i32| {
        let i = (((r.y - o.1 + y) as usize) * t.w + (r.x - o.0 + x) as usize) * 4;
        [t.rgba[i], t.rgba[i + 1], t.rgba[i + 2]]
    };
    let back = (3..58).all(|x| at(x, 31) == BLACK && at(x, 35) == BLACK);
    back.then(|| [at(3, 31), at(4, 32)])
}

/// **The progress button under a site and under its builder** (item 5618,
/// `update_progress@00824d20`): 61 by 39 at (139, 37), (38, 125) under a
/// closed bar, its press the site's `group` and `disband(0)`, as run2906's
/// 2019 and run2365's 2012 answered in the original. A builder on his way has
/// none (run2906's 44 and 91).
#[test]
fn a_site_s_button_stands_under_it_and_its_builder() {
    use sim::orders::{Body, Order, QueuePos};
    const SITE: i16 = 2050;
    const BUILDER: i16 = 3;
    for (closed, at) in [(false, (794, 954)), (true, (354, 1042))] {
        let Some(mut d) = city(closed) else {
            return;
        };
        let mut site = capital(&mut d).clone();
        (site.index, site.ty, site.active) = (SITE, record(FARM), false);
        site.city = None;
        site.queue.items.clear();
        site.garrison.clear();
        let sim = d.app.world.runner.sim_mut_for_a_test();
        sim.buildings.push(site);
        let b = sim.buildings.len() - 1;
        let u = sim.units.iter();
        let u = u
            .clone()
            .position(|u| u.alive() && u.owner == 0 && u.index == BUILDER);
        let u = u.expect("the builder");
        sim.units[u].orders.clear();
        let body = Body::Build(b);
        sim.units[u].orders.push_back(Order { flags: 0, body });
        for (o, building) in [(SITE, true), (BUILDER, false)] {
            d.app.input.selection = vec![sim::observe::ObjId { who: 0, o }];
            d.app.input.building = building;
            let v = frame::buttons::laid(&d.app.world, &d.app.input, SIZE);
            let r: Vec<_> = v.iter().map(|b| b.rect).collect();
            let (x, y) = at;
            assert_eq!(
                r,
                [hud::Rect { x, y, w: 61, h: 39 }],
                "{o}, closed {closed}"
            );
            let p = frame::selected_panel(&d.app.world, &d.app.input.selection);
            let line = p.and_then(|p| p.progress).expect("its line").line;
            assert!(line.starts_with("Constructing Farm "), "{line}");
            // Under the builder the picture and the frame alone (item 5638).
            let bar = hit_bar(&d, r[0]);
            let want = building.then_some([BLACK, GREEN]);
            assert_eq!(bar, want, "{o}'s hit bar, closed {closed}");
            let (x, y) = r[0].centre();
            assert_eq!(d.app.hit_test((x, y)), MouseWindow::Button(r[0]));
            let had = d.app.minted.len();
            d.click(MouseButton::Left, x, y);
            let [(_, 0, cmds)] = &d.app.minted[had..] else {
                panic!("{o}: {:?}", &d.app.minted[had..]);
            };
            // The second press repeats the group, which goes empty.
            let objects = if building { vec![SITE] } else { Vec::new() };
            let group = Command::Group { who: 0, objects };
            assert_eq!(cmds, &[group, Command::Disband { all: 0 }]);
        }
        // On his way: a move stands before the build.
        let sim = d.app.world.runner.sim_mut_for_a_test();
        let to = sim.buildings[b].pos;
        sim.add_move_order(u, to, sim::orders::MoveKind::MoveTo, QueuePos::First, false);
        assert!(!matches!(sim.units[u].orders[0].body, Body::Build(_)));
        let v = frame::buttons::laid(&d.app.world, &d.app.input, SIZE);
        assert_eq!(v, [], "on his way");
    }
}

/// `OPTION_ASSIMILATING`'s place in `options.xml`.
const ASSIMILATING: i32 = frame::buttons::OPTION_ASSIMILATING;

/// **A city not yet assimilated wears a dead button over its queue's** (item
/// 5644, `docs/CLIENT_INPUT.md` §145.2): the capital's race and its stamp
/// poked, with its queue and with none. It takes the mouse and its press sends
/// nothing; the queue's other buttons stand and send what they did; its line
/// is the original's percent, and its picture option `0xc1`'s.
#[test]
fn an_unassimilated_city_s_button_is_dead() {
    for (closed, (x, y)) in [(false, (794, 954)), (true, (354, 1042))] {
        let Some(mut d) = city(closed) else {
            return;
        };
        let laid = |d: &Driver| frame::buttons::laid(&d.app.world, &d.app.input, SIZE);
        let own = laid(&d);
        let b = capital(&mut d).city.expect("its city");
        let sim = d.app.world.runner.sim_mut_for_a_test();
        sim.cities.cities[b].race = Some(1);
        let rect = hud::Rect { x, y, w: 61, h: 39 };
        let press = |d: &mut Driver, r: hud::Rect| {
            let (x, y) = r.centre();
            assert_eq!(d.app.hit_test((x, y)), MouseWindow::Button(r));
            let had = d.app.minted.len();
            d.click(MouseButton::Left, x, y);
            d.click(MouseButton::Right, x, y);
            d.app.minted[had..].to_vec()
        };
        // With the queue: slot 0's alone is dead, and the rest are its own.
        let v = laid(&d);
        assert_eq!((v.len(), v[0].rect), (own.len(), rect), "closed {closed}");
        assert_eq!(v[1..], own[1..]);
        assert_eq!(press(&mut d, rect), [], "a queue's head, closed {closed}");
        assert!(!v[0].cell().slot.disable.is_positive(), "it is not greyed");
        let sent = press(&mut d, v[1].rect);
        let [(_, 0, cmds)] = &sent[..] else {
            panic!("{sent:?}");
        };
        assert!(matches!(
            cmds.last(),
            Some(Command::Unqueue { unit: 1, .. })
        ));
        let queued = compose_at(&d, rect);

        // With none: the dead one alone, beside the garrison's.
        capital(&mut d).queue.items.clear();
        let v = laid(&d);
        assert_eq!((v.len(), v[0].rect), (5, rect), "no queue, closed {closed}");
        assert_eq!(press(&mut d, rect), [], "no queue, closed {closed}");
        assert_eq!(hit_bar(&d, rect), None);
        assert!(queued == compose_at(&d, rect), "one picture, queue or none");

        // Its picture is the option's, cut to the button, in the frame.
        let art = frame::console_frame(&d.app.world, 0).expect("the art");
        let slot = art.slot_art.as_ref().expect("the slots");
        let of = frame::slots::Slot {
            option: ASSIMILATING,
            ty: -1,
            disable: 0,
            grid: (-1, -1),
        };
        let (_, whole) = slot.picture(&of).expect("the option's picture");
        let (col, row) = (whole.0 / (whole.2 + 1), whole.1 / (whole.3 + 1));
        assert_eq!((col, row), (1, 11), "TEX_ORDERS_0's {whole:?}");
        let mut want = selection::Texels {
            w: 61,
            h: 39,
            rgba: vec![0; 61 * 39 * 4],
        };
        let (face, over) = (slot.cut(&of, Some((61, 39))), slot.overlay(false));
        let look = frame::selected::Look::default();
        let whole = (0, 0, 61, 39);
        frame::selected::object_button_as(
            look,
            &mut want,
            (0, 0),
            whole,
            face,
            None,
            over,
            None,
            None,
        );
        assert!(want.rgba == queued, "option 0xc1's picture and the frame");

        // The original's own percents (§145.2), the founder's and the Turks'.
        for (frames, founder, turks, percent) in [
            (0, 1, false, 0),
            (500, 1, false, 25),
            (1900, 1, false, 95),
            (300, 0, false, 60),
            (200, 1, true, 30),
            (2600, 1, false, 130),
        ] {
            let sim = d.app.world.runner.sim_mut_for_a_test();
            sim.cities.nation[0].turks = turks;
            let c = &mut sim.cities.cities[b];
            (c.founder, c.assimilation_timer) = (founder, sim.frame - frames);
            let p = frame::selected_panel(&d.app.world, &d.app.input.selection);
            let p = p.and_then(|p| p.progress).expect("its line");
            println!("{frames} frames: {} of {}, {}", p.done, p.of, p.line);
            assert_eq!(p.line, format!("Assimilating City {percent}%"));
        }

        // Assimilated, it has none; nor has a rival's.
        let sim = d.app.world.runner.sim_mut_for_a_test();
        sim.cities.cities[b].race = Some(0);
        assert_eq!(laid(&d).len(), 4, "the garrison's alone");
        let p = frame::selected_panel(&d.app.world, &d.app.input.selection);
        assert_eq!(p.and_then(|p| p.progress), None);
    }
}

/// What `compose` draws on the 61 by 39 at `r`.
fn compose_at(d: &Driver, r: hud::Rect) -> Vec<u8> {
    let (t, o) = frame::buttons::compose(&d.app.world, &d.app.input, SIZE).expect("it is drawn");
    let row = |k: i32| {
        let i = ((r.y - o.1 + k) as usize * t.w + (r.x - o.0) as usize) * 4;
        t.rgba[i..i + r.w as usize * 4].to_vec()
    };
    (0..r.h).flat_map(row).collect()
}
