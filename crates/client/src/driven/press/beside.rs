//! Item 5654 (`docs/CLIENT_INPUT.md` §150): a building's train and research
//! rows stand while its bar lays a queue's button, an occupant's or the way
//! out, and a page of the bar's own stands them down.
use super::*;

const SIEGE_FACTORY: i32 = 0x1ae;
const UNIVERSITY: i32 = 0x1a4;
const LIBRARY: i32 = 0x1b3;
const MARKET: i32 = 0x1b4;
const TREBUCHET: i32 = 266;
/// The infantry a Medieval Barracks trains.
const HEAVY: i32 = 84;
const SCHOLAR: i32 = 0x34;
const SIZE: (i32, i32) = (1920, 1080);

/// The stage in the Medieval Age, its technologies had.
fn medieval() -> Option<Stage> {
    let mut s = stage(false)?;
    s.age(2);
    Some(s)
}

impl Stage {
    /// Slot 0 in age `ages`, every technology up to it had and none past.
    fn age(&mut self, ages: i32) {
        let sim = self.d.app.world.runner.sim_mut_for_a_test();
        let (tree, setup) = (&sim.tables.tech_tree, &sim.tables.setup);
        let p = &mut sim.tech[0];
        p.ages = ages;
        for (t, had) in p.tech.iter_mut().enumerate() {
            *had = tree.age_in(setup, t) <= ages;
        }
        (self.known, self.ages) = (p.tech.clone(), p.ages);
    }

    fn select(&mut self, sel: Sel) {
        let n = Needs {
            sel,
            page: None,
            learned: false,
            armed: false,
            upgrade: None,
        };
        self.set(&n, false);
    }

    /// A finished building of `ty` for the stage's own, in place of its last.
    fn plant(&mut self, ty: i32) {
        let sim = self.d.app.world.runner.sim_mut_for_a_test();
        let at = sim.buildings[self.capital].pos;
        let at = sim::Pos::new(at.x, at.y + 4_000);
        let mut setup = sim.setup();
        self.plain = setup.init_build(0, (ty - BUILD0) as usize, at, false);
        setup.activate(self.plain, false, true);
        self.select(Sel::Building(ty));
    }

    /// `n` of a `TypeIndex` queued in the stage's building, paid for;
    /// false where the simulation refuses one.
    fn queue(&mut self, ty: i32, n: usize) -> bool {
        let techs = &self.d.app.world.names.roster.techs;
        let tech = techs.iter().find(|t| t.0 == ty).map(|t| t.1);
        let sim = self.d.app.world.runner.sim_mut_for_a_test();
        (0..n).all(|_| {
            sim.economy.ledgers[0].bucket = [1_000_000; 6];
            let laid = match tech {
                Some(t) => sim.queue_tech(self.plain, t),
                None => sim.queue_up(self.plain, (ty - UNIT0) as usize),
            };
            laid.is_ok()
        })
    }

    fn cells(&self) -> Vec<hud::Cell> {
        frame::laid_cells(&self.d.app.world, &self.d.app.input, SIZE)
    }

    /// The rows drawn beside `cells`.
    fn rows(&self, cells: &[hud::Cell]) -> Vec<hud::RosterButton> {
        let scene = self.d.app.world.runner.scene(Some(0));
        let sim = Some(self.d.app.world.runner.sim());
        hud::roster_beside(&self.d.app.input, &scene, sim, SIZE, cells)
    }

    /// What a click at a row's place sends: the last command, if any.
    fn click_at(&mut self, r: hud::Rect) -> Option<Command> {
        let n = self.d.app.minted.len();
        let selection = self.d.app.input.selection.clone();
        let (x, y) = r.centre();
        self.d.click(MouseButton::Left, x, y);
        assert_eq!(self.d.app.input.selection, selection, "a press on the bar");
        self.d.app.minted.get(n).and_then(|o| o.2.last().cloned())
    }

    /// The occupants of the building of the stage's.
    fn hold(&mut self, unit: Option<i32>) {
        let o = unit.map(|t| self.placed[&t].o);
        let sim = self.d.app.world.runner.sim_mut_for_a_test();
        let of = |o| sim.units.iter().position(|u| u.owner == 0 && u.index == o);
        sim.buildings[self.plain].garrison = o.and_then(of).into_iter().collect();
    }
}

fn meets(a: hud::Rect, b: hud::Rect) -> bool {
    a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
}

/// **A building's rows stand, and answer, whatever is queued or inside.**
#[test]
fn a_building_s_rows_answer_with_somebody_inside_and_with_a_queue() {
    let Some(mut s) = medieval() else {
        return;
    };
    let mut wrong = Vec::new();
    // The building, who goes in, and what is queued by its own row.
    for (ty, inside, queued) in [
        (SIEGE_FACTORY, Some(CATAPULT), None),
        (SIEGE_FACTORY, None, Some(TREBUCHET)),
        (BARRACKS, None, Some(HEAVY)),
        (BARRACKS, Some(SOLDIER), None),
        (UNIVERSITY, Some(SCHOLAR), None),
        (UNIVERSITY, None, Some(SCHOLAR)),
    ] {
        s.plant(ty);
        let what = format!("{ty:#x}, {inside:?} inside, {queued:?} queued");
        let empty = s.cells();
        let whole = s.rows(&empty);
        assert!(!whole.is_empty(), "{what}: rows with nobody inside");
        for phase in ["before", "during", "after"] {
            if phase == "during" {
                s.hold(inside);
                if let Some(q) = queued {
                    assert!(s.queue(q, 1), "{what}");
                }
                assert_ne!(s.cells(), empty, "{what}: the bar lays a cell");
            } else if phase == "after" {
                s.hold(None);
                let sim = s.d.app.world.runner.sim_mut_for_a_test();
                sim.buildings[s.plain].queue.items.clear();
                assert_eq!(s.cells(), empty, "{what}: the bar as it was");
            }
            for row in &whole {
                let want = (!row.greyed()).then_some(Command::QueueUp {
                    unit: row.ty(),
                    num: 1,
                });
                let got = s.click_at(row.rect);
                if got != want {
                    wrong.push(format!(
                        "{what}, {phase}, row {}: {got:?} for {want:?}",
                        row.ty()
                    ));
                }
            }
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
}

/// **Two buildings' rows stand beside the way out they share**, as one's do.
#[test]
fn two_buildings_rows_stand_beside_the_way_out() {
    let Some(mut s) = medieval() else {
        return;
    };
    s.plant(BARRACKS);
    let first = s.d.app.input.selection.clone();
    s.plant(BARRACKS);
    s.d.app.input.selection.extend(first);
    let whole = s.rows(&s.cells());
    assert_eq!((s.cells(), whole.len()), (vec![], 7));
    s.hold(Some(SOLDIER));
    assert!(!s.cells().is_empty(), "the way out");
    assert_eq!(s.rows(&s.cells()), whole);
    let _ = std::fs::remove_dir_all(&s.saves);
}

/// **A page of the bar's own stands its rows down**: a city's, a Library's
/// and a Market's, empty, held and at work, a group of units' and a
/// Citizen's build page.
#[test]
fn a_page_of_the_bar_s_own_has_no_rows_beside_it() {
    let Some(mut s) = medieval() else {
        return;
    };
    let mut told = Vec::new();
    let mut tell = |s: &Stage, what: String| {
        let (all, beside) = (s.rows(&[]).len(), s.rows(&s.cells()).len());
        told.push((what, all > 0, beside));
    };
    for (ty, trains) in [(0x19e, Some(CITIZEN)), (LIBRARY, None), (MARKET, Some(59))] {
        if ty == 0x19e {
            s.plain = s.capital;
            s.select(Sel::City);
        } else {
            s.plant(ty);
        }
        tell(&s, format!("{ty:#x} empty"));
        s.hold(Some(CITIZEN));
        tell(&s, format!("{ty:#x} held"));
        s.hold(None);
        if let Some(t) = trains {
            assert!(s.queue(t, 2), "{ty:#x}");
            tell(&s, format!("{ty:#x} queued"));
        }
    }
    s.select(Sel::Unit(CITIZEN));
    s.d.app.input.page = Some(0);
    tell(&s, "a build page".into());
    s.d.app.input.page = None;
    let other = s.placed[&SOLDIER];
    s.d.app.input.selection.push(other);
    tell(&s, "a group".into());
    let _ = std::fs::remove_dir_all(&s.saves);
    println!("{told:?}");
    assert_eq!(told.len(), 10);
    let wrong: Vec<_> = told.iter().filter(|t| !t.1 || t.2 != 0).collect();
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// **Every building that is no page of the bar's keeps its rows, whatever
/// heads its queue** (§150.2), in each age and under either bar; and of
/// them the sixth alone shares pixels with a cell, a queue's under an open
/// bar. There the cell takes the press, as it lies over the row.
#[test]
fn every_building_keeps_its_rows_and_the_sixth_alone_meets_a_cell() {
    let Some(mut s) = medieval() else {
        return;
    };
    let (mut bars, mut met, mut wrong) = (0, BTreeMap::new(), Vec::new());
    let mut refused = std::collections::BTreeSet::new();
    for age in 0..8 {
        s.age(age);
        for ty in (0x1a4..=0x1be).filter(|t| ![LIBRARY, MARKET].contains(t)) {
            s.plant(ty);
            let live: Vec<_> = s.rows(&[]).into_iter().filter(|b| !b.greyed()).collect();
            let trains = live
                .iter()
                .find(|b| b.ty() < BUILD0 && b.button.option == input::OPTION_TRAIN);
            for head in &live {
                let sim = s.d.app.world.runner.sim_mut_for_a_test();
                sim.buildings[s.plain].queue.items.clear();
                if !s.queue(head.ty(), 1) {
                    refused.insert(head.ty());
                    continue;
                }
                // The rows of this state, a research queued out of them.
                let whole = s.rows(&[]);
                for more in [0, 1, 3] {
                    match trains {
                        Some(t) if more > 0 => assert!(s.queue(t.ty(), more)),
                        _ if more > 0 => continue,
                        _ => {}
                    }
                    for closed in [false, true] {
                        s.d.app.input.bar_closed = closed;
                        let cells = s.cells();
                        bars += 1;
                        if cells.is_empty() || s.rows(&cells) != whole {
                            wrong.push(format!("age {age}, {ty:#x}, {} queued", head.ty()));
                        }
                        for (k, row) in whole.iter().enumerate() {
                            let over = |c: &&hud::Cell| meets(c.rect, row.rect);
                            for c in cells.iter().filter(over) {
                                *met.entry((k + 1, closed, c.slot.option)).or_insert(0) += 1;
                            }
                        }
                    }
                    s.d.app.input.bar_closed = false;
                }
            }
            let sim = s.d.app.world.runner.sim_mut_for_a_test();
            sim.buildings[s.plain].queue.items.clear();
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    println!("{bars} bars, the rows that meet a cell: {met:?}, refused {refused:?}");
    assert!(wrong.is_empty(), "{} of {bars}: {wrong:#?}", wrong.len());
    let queue = frame::buttons::OPTION_QUEUE;
    let sixth: Vec<_> = met.keys().copied().collect();
    assert_eq!(sixth, [(6, false, queue)]);
    // The Senate's second choices, which wait for the first of their pair.
    assert_eq!(Vec::from_iter(refused), [624, 626, 628]);
}

/// Eject All on slot 1's building 2000 with slot 0's unit inside, as
/// `GroupOut::issue_eject_all@00708b90` writes it from the cell's press
/// (`Options::exec(31, -1, 0)`, run on a city, a Tower, a Market and an
/// Airbase; item 5655).
const THEIRS: &str = "000101d0071a0000000000000000d007000001000000";

/// **The way out of an ally's building, pressed** (item 5655,
/// `docs/CLIENT_INPUT.md` §131.2), sends what J sends there, the
/// original's bytes, on every type. With nobody inside the page shows no
/// button at all, so none is moved; two selected have no such cell.
#[test]
fn an_ally_s_way_out_sends_the_original_s_bytes() {
    let Some(mut s) = medieval() else {
        return;
    };
    let citizen = s.placed[&CITIZEN];
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
    let u = sim.unit_by_o(0, citizen.o).expect("a Citizen");
    let theirs = |b: &sim::Building| b.owner == 1 && b.alive;
    let first = sim.buildings.iter().position(theirs).expect("slot 1's");
    let village = sim.buildings[first].ty.expect("a type") as i32 + BUILD0;
    let at = sim.buildings[first].pos;
    (sim.leaders.allied[0][1], sim.leaders.allied[1][0]) = (true, true);
    let types = [
        village, 0x1b7, BARRACKS, UNIVERSITY, LIBRARY, MARKET, 0x1bf, 0x1a1,
    ];
    let mut wrong = Vec::new();
    let mut last = first;
    for ty in types {
        let sim = s.d.app.world.runner.sim_mut_for_a_test();
        let mut setup = sim.setup();
        let spot = sim::Pos::new(at.x, at.y + 4_000);
        let b = setup.init_build(1, (ty - BUILD0) as usize, spot, false);
        setup.activate(b, false, true);
        let id = |s: &Stage, b: usize| ObjId {
            who: 1,
            o: s.d.app.world.runner.sim().buildings[b].index,
        };
        let one = id(&s, b);
        s.d.app.input.building = true;
        s.d.app.input.selection = vec![one];
        let shown = |s: &Stage| {
            let cells = s.cells();
            let rows = s.rows(&cells);
            let rects = cells.iter().map(|c| c.rect);
            Vec::from_iter(rects.chain(rows.iter().map(|r| r.rect)))
        };
        let way = |s: &Stage| {
            let cells = s.cells();
            let mut all = cells
                .iter()
                .filter(|c| c.slot.option == input::OPTION_EJECT_ALL);
            all.next().map(|c| c.rect)
        };
        assert_eq!(shown(&s), [], "{ty:#x}: a page with nobody inside");
        let sim = s.d.app.world.runner.sim_mut_for_a_test();
        sim.buildings[b].garrison = vec![u];
        let mut want = super::six::bytes(THEIRS);
        want[3..5].copy_from_slice(&one.o.to_le_bytes());
        want[14..18].copy_from_slice(&i32::from(one.o).to_le_bytes());
        let cell = way(&s).expect("the way out");
        for j in [false, true] {
            s.d.app.input.sent = Default::default();
            let n = s.d.app.minted.len();
            if j {
                s.press(0x4a);
            } else {
                let _ = s.click_at(cell);
            }
            let orders = s.d.app.minted[n..].iter();
            let got: Vec<_> = orders.map(|o| rondata::commands::encode(&o.2)).collect();
            if got.concat() != want {
                wrong.push(format!("{ty:#x}, J {j}: {got:x?}, not {want:x?}"));
            }
        }
        // Two of the ally's: no cell, and a click where it stood sends none.
        let other = id(&s, last);
        s.d.app.input.selection.push(other);
        if way(&s).is_some() || s.click_at(cell).is_some() {
            wrong.push(format!("{ty:#x}: two selected"));
        }
        s.d.app.world.runner.sim_mut_for_a_test().buildings[b].garrison = vec![];
        last = b;
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
}

/// **The slot's own page beside a decoy, and a site's** (item 5655): the
/// buttons a building of the garrison's table shows with nobody inside
/// send the same with a decoy in it, finished or not.
#[test]
fn a_building_s_buttons_answer_beside_a_decoy_and_on_a_site() {
    let Some(mut s) = medieval() else {
        return;
    };
    let (mut wrong, mut pressed) = (Vec::new(), 0);
    let types = [
        0x19e, 0x1a1, UNIVERSITY, 0x1a5, BARRACKS, 0x1ac, LIBRARY, MARKET, 0x1b7, 0x1b9, 0x1bb,
        0x1bd, 0x1be, 0x1bf, 0x208, 0x216,
    ];
    for ty in types {
        s.plant(ty);
        s.d.app.input.building = true;
        for done in [true, false] {
            let sim = s.d.app.world.runner.sim_mut_for_a_test();
            sim.buildings[s.plain].active = done;
            let o = s.placed[&SOLDIER].o;
            let u = sim.unit_by_o(0, o).expect("the soldier");
            sim.units[u].decoy = true;
            let cells = s.cells();
            let mut page: Vec<_> = cells.iter().map(|c| c.rect).collect();
            page.extend(s.rows(&cells).iter().map(|r| r.rect));
            let sent: Vec<_> = page.iter().map(|&r| s.click_at(r)).collect();
            s.hold(Some(SOLDIER));
            for (r, was) in page.iter().zip(&sent) {
                pressed += 1;
                let now = s.click_at(*r);
                if now != *was {
                    wrong.push(format!("{ty:#x}, {done}, {r:?}: {now:?}, not {was:?}"));
                }
            }
            s.hold(None);
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    println!("{pressed} buttons pressed");
    assert!(
        pressed > 0 && wrong.is_empty(),
        "{}:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// `IFaceMain::update_visibility@00809980`'s types for the second options
/// window, `iface_options_building` (item 5676, §158).
const WINDOWED: [i32; 9] = [
    0x1ab, 0x1ac, 0x1ad, 0x1ae, 0x1af, 0x1b0, 0x1b1, 0x1b2, 0x1bf,
];

/// **No box a building shows stands on the minimap, and none takes a click
/// there** (item 5676, §158): the nine types in eight ages, every cell and
/// every row, each that touches the minimap's rectangle pressed there.
#[test]
fn no_train_box_takes_a_click_on_the_minimap() {
    let Some(mut s) = medieval() else {
        return;
    };
    let (mut boxes, mut shown, mut wrong) = (0, BTreeMap::new(), Vec::new());
    for age in 0..8 {
        s.age(age);
        for ty in WINDOWED {
            s.plant(ty);
            let map = frame::bar_windows(&s.d.app.world, &s.d.app.input, SIZE)
                .into_iter()
                .find(|w| w.0 == frame::BarWindow::MiniMap)
                .expect("the minimap")
                .1;
            let cells = s.cells();
            let mut rects: Vec<_> = cells.iter().map(|c| c.rect).collect();
            rects.extend(s.rows(&cells).iter().map(|r| r.rect));
            boxes += rects.len();
            *shown.entry(ty).or_insert(0) += rects.len();
            for r in rects.into_iter().filter(|r| meets(*r, map)) {
                let sent = s.click_at(r);
                wrong.push(format!("age {age}, {ty:#x}, {r:?}: {sent:?}"));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    println!("{boxes} boxes, {} on the minimap", wrong.len());
    assert!(shown.values().all(|&n| n > 0), "{shown:?}");
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
}
