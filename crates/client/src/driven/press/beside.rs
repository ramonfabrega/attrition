//! Item 5654 (`docs/CLIENT_INPUT.md` §150): a building's train and research
//! rows stand while its bar lays a queue's button, an occupant's or the way
//! out, and a page of the bar's own stands them down.
use super::*;
use frame::slots::Slot;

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

    pub(super) fn select(&mut self, sel: Sel) {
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
    pub(super) fn plant(&mut self, ty: i32) {
        let sim = self.d.app.world.runner.sim_mut_for_a_test();
        let at = sim.buildings[self.capital].pos;
        let at = sim::Pos::new(at.x, at.y + 4_000);
        let mut setup = sim.setup();
        self.plain = setup.init_build(0, (ty - BUILD0) as usize, at, false);
        setup.activate(self.plain, false, true);
        // In the capital's, where it stands too far for one (item 5710).
        let city = sim.buildings[self.capital].city;
        let plain = &mut sim.buildings[self.plain];
        plain.city = plain.city.or(city);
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

    pub(super) fn cells(&self) -> Vec<hud::Cell> {
        frame::laid_cells(&self.d.app.world, &self.d.app.input, SIZE)
    }

    /// The minimap's window under an open bar.
    fn minimap(&self) -> hud::Rect {
        let mut windows =
            frame::bar_windows(&self.d.app.world, &self.d.app.input, SIZE).into_iter();
        let map = windows.find(|w| w.0 == frame::BarWindow::MiniMap);
        map.expect("the minimap").1
    }

    /// The rows drawn beside `cells`.
    fn rows(&self, cells: &[hud::Cell]) -> Vec<hud::RosterButton> {
        let scene = self.d.app.world.runner.scene(Some(0));
        let sim = Some(self.d.app.world.runner.sim());
        hud::roster_beside(&self.d.app.input, &scene, sim, SIZE, cells)
    }

    /// The trains and researches shown, the bar's typed cells and the rows
    /// beside them: the type, whether it is greyed, and where.
    fn offers(&self) -> Vec<(i32, bool, hud::Rect)> {
        let cells = self.cells();
        let typed = cells.iter().filter(|c| c.slot.ty >= 0);
        let typed = typed.map(|c| (c.slot.ty, c.slot.disable != 0, c.rect));
        let rows = self.rows(&cells).into_iter();
        typed
            .chain(rows.map(|r| (r.ty(), r.greyed(), r.rect)))
            .collect()
    }

    /// What a click at a row's place sends: the last command, if any.
    pub(super) fn click_at(&mut self, r: hud::Rect) -> Option<Command> {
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
        let whole = s.offers();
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
            for &(ty, greyed, rect) in &whole {
                let want = (!greyed).then_some(Command::QueueUp { unit: ty, num: 1 });
                let got = s.click_at(rect);
                if got != want {
                    wrong.push(format!("{what}, {phase}, row {ty}: {got:?} for {want:?}"));
                }
            }
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
}

/// **Two or three Barracks lay one's cells** (item 5696,
/// `docs/CLIENT_INPUT.md` §131.1), in the ordinary window, whose first row
/// stands above the trainers' own, with no row of text and none on the
/// minimap; a train's press names every one, and the way out stands beside
/// them where one holds somebody.
#[test]
fn two_barracks_lay_one_s_cells_in_the_ordinary_window() {
    let Some(mut s) = medieval() else {
        return;
    };
    let options = |cells: &[hud::Cell]| Vec::from_iter(cells.iter().map(|c| c.slot));
    s.plant_group(BARRACKS, 1);
    let one = s.cells();
    assert_eq!(one.len(), 8, "seven of its own and the rally point");
    for n in [2, 3] {
        let bodies = s.plant_group(BARRACKS, n);
        let cells = s.cells();
        assert_eq!(options(&cells), options(&one), "{n}");
        assert_eq!(s.rows(&cells), [], "{n}: rows of text");
        let map = s.minimap();
        assert!(cells.iter().all(|c| !meets(c.rect, map)), "{n}");
        for (c, alone) in cells.iter().zip(&one) {
            let above = alone.rect.y - c.rect.y;
            // `window.py`: a first row at 916 for a group's, 937 for one's,
            // and the last at 1039 for both.
            assert_eq!(above > 0, c.slot.grid.1 < 2, "{n}: {c:?}, {alone:?}");
        }
        let objects = bodies
            .iter()
            .map(|&b| s.d.app.world.runner.sim().buildings[b].index);
        let objects = Vec::from_iter(objects);
        let live = cells
            .iter()
            .filter(|c| c.slot.option == input::OPTION_TRAIN);
        for (k, c) in live.enumerate() {
            let sent = s.d.app.minted.len();
            let unit = c.slot.ty;
            assert_eq!(s.click_at(c.rect), Some(Command::QueueUp { unit, num: 1 }));
            let objects = if k == 0 { objects.clone() } else { vec![] };
            let group = Command::Group { who: 0, objects };
            assert_eq!(s.d.app.minted[sent].2[0], group, "{n}, {unit}");
        }
        s.pose_group(&bodies, &vec![(BARRACKS, true, 0); n]);
        s.plain = bodies[n - 1];
        s.hold(Some(SOLDIER));
        let held = options(&s.cells());
        let more = Vec::from_iter(held.iter().filter(|c| !options(&one).contains(c)));
        assert_eq!(more.len(), 1, "{n}: {more:?}");
        assert_eq!(
            (more[0].option, more[0].grid),
            (input::OPTION_EJECT_ALL, (2, 3))
        );
    }
    let _ = std::fs::remove_dir_all(&s.saves);
}

/// **Two Libraries open the Library's own window** (item 5696), and one that
/// is not finished, or a Barracks beside them, does not.
#[test]
fn two_libraries_open_the_library_s_window() {
    let Some(mut s) = medieval() else {
        return;
    };
    let bodies = s.plant_group(LIBRARY, 2);
    let city = s.d.app.world.runner.sim().buildings[s.capital].city;
    for &b in &bodies {
        s.d.app.world.runner.sim_mut_for_a_test().buildings[b].city = city;
    }
    let mut told = Vec::new();
    for (second, done) in [(LIBRARY, true), (LIBRARY, false), (BARRACKS, true)] {
        s.pose_group(&bodies, &[(LIBRARY, true, 0), (second, done, 0)]);
        let library = frame::panels(&s.d.app.world, &s.d.app.input).library;
        let cells = s.cells();
        let own = cells.iter().filter(|c| frame::library::is_window(&c.slot));
        told.push((library, own.count(), cells.len()));
        assert_eq!(s.rows(&cells), [], "{second:#x}, {done}");
    }
    s.pose_group(&bodies[..1], &[(LIBRARY, true, 0)]);
    let one = s.cells();
    let _ = std::fs::remove_dir_all(&s.saves);
    let whole = one.iter().filter(|c| frame::library::is_window(&c.slot));
    assert!(!one.is_empty());
    let whole = (true, whole.count(), told[0].2);
    assert_eq!(told, [whole, (false, 0, 0), (false, 0, 0)]);
}

/// **A Missile Silo's ground attack is its B** (item 5696): the cell at
/// (2, 0), with somebody inside, arms the pick and sends nothing.
#[test]
fn a_silo_s_cell_arms_the_ground_attack() {
    let Some(mut s) = medieval() else {
        return;
    };
    s.age(7);
    s.plant(input::MISSILE_SILO);
    let ground = |s: &Stage| {
        let mut cells = s.cells().into_iter();
        cells.find(|c| c.slot.option == input::OPTION_ATTACK_GROUND)
    };
    assert_eq!(ground(&s), None, "nobody inside");
    s.hold(Some(SOLDIER));
    let cell = ground(&s).expect("the ground attack");
    assert_eq!(cell.slot.grid, (2, 0));
    assert_eq!(s.click_at(cell.rect), None);
    let _ = std::fs::remove_dir_all(&s.saves);
    assert_eq!(s.d.app.input.picking, Some(input::OPTION_ATTACK_GROUND));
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
    let trainer = (BARRACKS, Some(HEAVY));
    for (ty, trains) in [
        (0x19e, Some(CITIZEN)),
        (LIBRARY, None),
        (MARKET, Some(59)),
        trainer,
    ] {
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
    assert_eq!(told.len(), 13);
    let wrong: Vec<_> = told.iter().filter(|t| !t.1 || t.2 != 0).collect();
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// The buildings with a box on the minimap: five before item 5696, the
/// Senate and the four forts, whose rows of text ran under it.
const ON_THE_MINIMAP: [i32; 0] = [];

/// **Every building's options are its cells, and none stands on the
/// minimap, whatever heads its queue** (item 5696, §158.4; §150.2), in each
/// age and under either bar: no row of text, and no two boxes share a pixel.
#[test]
fn every_building_lays_its_cells_and_no_row() {
    let Some(mut s) = medieval() else {
        return;
    };
    let (mut bars, mut wrong) = (0, Vec::new());
    let mut refused = std::collections::BTreeSet::new();
    let mut over_map = std::collections::BTreeSet::new();
    for age in 0..8 {
        s.age(age);
        for ty in (0x1a4..=0x1be)
            .filter(|t| ![LIBRARY, MARKET].contains(t) && !frame::slots::windowed(*t))
        {
            s.plant(ty);
            let live = Vec::from_iter(s.cells().into_iter().filter(|c| c.slot.disable == 0));
            let typed = live.iter().filter(|c| c.slot.ty >= 0);
            let trains = live.iter().find(|c| c.slot.option == input::OPTION_TRAIN);
            for head in typed.map(|c| c.slot.ty) {
                let sim = s.d.app.world.runner.sim_mut_for_a_test();
                sim.buildings[s.plain].queue.items.clear();
                if !s.queue(head, 1) {
                    refused.insert(head);
                    continue;
                }
                for more in [0, 1, 3] {
                    match trains {
                        Some(t) if more > 0 => assert!(s.queue(t.slot.ty, more)),
                        _ if more > 0 => continue,
                        _ => {}
                    }
                    let map = s.minimap();
                    for closed in [false, true] {
                        s.d.app.input.bar_closed = closed;
                        let cells = s.cells();
                        bars += 1;
                        let rows = s.rows(&cells);
                        let boxes = cells.iter().map(|c| c.rect);
                        let boxes = Vec::from_iter(boxes.chain(rows.iter().map(|r| r.rect)));
                        let shared = (1..boxes.len())
                            .any(|i| boxes[..i].iter().any(|b| meets(*b, boxes[i])));
                        if cells.is_empty() || !rows.is_empty() || shared {
                            wrong.push(format!("age {age}, {ty:#x}, {head} queued, {closed}"));
                        }
                        if !closed && boxes.iter().any(|b| meets(*b, map)) {
                            over_map.insert(ty);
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
    println!("{bars} bars, refused {refused:?}, on the minimap: {over_map:x?}");
    assert!(
        bars > 0 && wrong.is_empty(),
        "{} of {bars}: {wrong:#?}",
        wrong.len()
    );
    assert_eq!(Vec::from_iter(over_map), ON_THE_MINIMAP);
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
/// button at all, so none is moved; two selected have no such cell. A
/// Library's window hides it (item 5720, run: `r5720d.py`), its buttons its
/// owner's and dead, and J alone sends.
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
        if ty == LIBRARY {
            let cells = s.cells();
            let dead = |c: &hud::Cell| c.slot.disable & frame::slots::DARK != 0;
            assert!(!cells.is_empty() && cells.iter().all(dead), "{cells:?}");
        } else {
            assert_eq!(shown(&s), [], "{ty:#x}: a page with nobody inside");
        }
        let sim = s.d.app.world.runner.sim_mut_for_a_test();
        sim.buildings[b].garrison = vec![u];
        let mut want = super::six::bytes(THEIRS);
        want[3..5].copy_from_slice(&one.o.to_le_bytes());
        want[14..18].copy_from_slice(&i32::from(one.o).to_le_bytes());
        let cell = way(&s);
        assert_eq!(cell.is_none(), ty == LIBRARY, "{ty:#x}: the way out");
        for j in [false, true] {
            if cell.is_none() && !j {
                continue;
            }
            s.d.app.input.sent = Default::default();
            let n = s.d.app.minted.len();
            if j {
                s.press(0x4a);
            } else {
                let _ = cell.map(|c| s.click_at(c));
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
        if way(&s).is_some() || cell.is_some_and(|c| s.click_at(c).is_some()) {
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
            // The rally cell's pick would lay another bar (item 5698).
            let press = |s: &mut Stage, r| {
                let sent = s.click_at(r);
                s.d.app.input.exec_no_option();
                sent
            };
            let sent: Vec<_> = page.iter().map(|&r| press(&mut s, r)).collect();
            s.hold(Some(SOLDIER));
            for (r, was) in page.iter().zip(&sent) {
                pressed += 1;
                let now = press(&mut s, *r);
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
            let map = s.minimap();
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

impl Stage {
    /// Slot 0's age, nation and technologies had, a bit each by
    /// `TypeIndex`, and the lobby's first and last ages: `tools/recomp/train_grid.py`'s input line.
    fn train_case(&self) -> String {
        let sim = self.d.app.world.runner.sim();
        let p = &sim.tech[0];
        let mut had = [0u8; 101];
        let units = sim.tables.unit_types.iter().map(|u| u.tree).zip(UNIT0..);
        let builds = sim.tables.build_types.iter().map(|b| b.tree).zip(BUILD0..);
        let techs = &self.d.app.world.names.roster.techs;
        let techs = techs.iter().map(|t| (Some(t.1), t.0));
        for (tree, ty) in units.chain(builds).chain(techs) {
            if tree.is_some_and(|t| p.tech[t]) {
                had[ty as usize / 8] |= 1 << (ty % 8);
            }
        }
        let had: String = had.iter().map(|b| format!("{b:02x}")).collect();
        let lobby = &sim.tables.setup;
        format!(
            "{} {} {had} {} {}\n",
            p.ages, p.tribe, lobby.starting_age, lobby.ending
        )
    }
}

/// `~/ron-data/train-grid/run1164.tsv`, by (age, type, finished): the
/// original's adds, in their order.
fn train_grid() -> Option<BTreeMap<(i32, i32, bool), Vec<Slot>>> {
    let home = std::path::PathBuf::from(std::env::var_os("HOME")?);
    let text = std::fs::read_to_string(home.join("ron-data/train-grid/run1164.tsv")).ok()?;
    let mut out = BTreeMap::new();
    for line in text.lines() {
        let row: Vec<i32> = line.split('\t').map(|v| v.parse().unwrap()).collect();
        let [age, of, active, option, x, y, ty, disable] = row[..] else {
            panic!("a row of eight: {line}");
        };
        assert_ne!(option, -1, "a run that did not return: {line}");
        let add = Slot {
            option,
            ty,
            disable,
            grid: (x, y),
        };
        let adds: &mut Vec<_> = out.entry((age, of, active != 0)).or_default();
        adds.push(add);
    }
    Some(out)
}

/// **The window's cells are the original's in every age** (item 5676,
/// §158): `BuildOut::make_options@00629ed0` run for the nine types in eight
/// ages, finished and not (`tools/recomp/train_grid.py` on run1164's
/// packet, the nation, the ages, the technologies and the lobby the
/// stage's own),
/// against what the bar lays: option, type, `disable` and cell.
#[test]
fn the_window_s_cells_are_the_original_s() {
    let Some(mut s) = medieval() else {
        return;
    };
    let theirs = train_grid();
    let (mut cases, mut wrong, mut count) = (String::new(), Vec::new(), (0, 0, 0));
    for age in 0..8 {
        s.age(age);
        cases.push_str(&s.train_case());
        for (ty, active) in WINDOWED.into_iter().flat_map(|t| [(t, true), (t, false)]) {
            let Some(theirs) = &theirs else { continue };
            s.plant(ty);
            let sim = s.d.app.world.runner.sim_mut_for_a_test();
            sim.buildings[s.plain].active = active;
            let mut ours = frame::laid_slots(&s.d.app.world, &s.d.app.input);
            let mut want = frame::slots::place(&theirs[&(age, ty, active)], (5, 4));
            ours.sort_by_key(|c| (c.grid.1, c.grid.0));
            want.sort_by_key(|c| (c.grid.1, c.grid.0));
            count.0 += usize::from(ours == want);
            count.1 += 1;
            count.2 += want.len();
            if ours != want {
                let but = |a: &[Slot], b: &[Slot]| {
                    Vec::from_iter(a.iter().filter(|s| !b.contains(s)).copied())
                };
                let (more, less) = (but(&ours, &want), but(&want, &ours));
                wrong.push(format!(
                    "age {age}, {ty:#x}, {active}: ours {more:?}, theirs {less:?}"
                ));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    if let Some(path) = std::env::var_os("RON_TRAIN_CASES") {
        std::fs::write(path, &cases).expect("the cases' file");
    }
    if theirs.is_none() {
        println!("skipping: no ~/ron-data/train-grid/run1164.tsv");
        return;
    }
    println!("TRAIN_GRID {count:?}");
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
    assert_eq!(count, TRAIN_GRID);
}

/// (bars alike, bars, the original's cells) of
/// [`the_window_s_cells_are_the_original_s`].
const TRAIN_GRID: (usize, usize, usize) = (144, 144, 612);

/// **No two of a trainer's buttons share a pixel** (item 5676, §158): the
/// window's cells, the queue's and the rows, the nine types in eight ages,
/// with none queued and with five, under either bar.
#[test]
fn a_trainer_s_buttons_share_no_pixel() {
    let Some(mut s) = medieval() else {
        return;
    };
    let (mut bars, mut queued, mut wrong) = (0, 0, Vec::new());
    for age in 0..8 {
        s.age(age);
        for ty in WINDOWED {
            s.plant(ty);
            let cells = s.cells();
            let train = cells
                .iter()
                .find(|c| c.slot.option == input::OPTION_TRAIN && c.slot.disable == 0);
            for n in [0, 5] {
                match train {
                    Some(t) if n > 0 => {
                        assert!(s.queue(t.slot.ty, n));
                        queued += 1;
                    }
                    None if n > 0 => continue,
                    _ => {}
                }
                for closed in [false, true] {
                    s.d.app.input.bar_closed = closed;
                    let cells = s.cells();
                    let rows = s.rows(&cells);
                    let rects: Vec<_> = cells
                        .iter()
                        .map(|c| c.rect)
                        .chain(rows.iter().map(|r| r.rect))
                        .collect();
                    bars += 1;
                    for (i, a) in rects.iter().enumerate() {
                        for b in rects[..i].iter().filter(|b| meets(*a, **b)) {
                            wrong.push(format!("age {age}, {ty:#x}, {n}, {closed}: {a:?} {b:?}"));
                        }
                    }
                }
                s.d.app.input.bar_closed = false;
            }
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    println!("{bars} bars, {queued} with a queue");
    assert!(queued > 0 && wrong.is_empty(), "{wrong:#?}");
}

/// **Every cell of a trainer's window sends its own order** (item 5676,
/// §158), a greyed one none.
#[test]
fn every_cell_of_a_trainer_s_window_answers() {
    let Some(mut s) = medieval() else {
        return;
    };
    let (mut told, mut wrong) = (BTreeMap::new(), Vec::new());
    for age in [2, 7] {
        s.age(age);
        for ty in WINDOWED {
            s.plant(ty);
            for c in s.cells() {
                let (option, unit) = (c.slot.option, c.slot.ty);
                if c.slot.disable == 0 && option == input::OPTION_GATHER {
                    continue; // a pick, which sends nothing yet
                }
                let got = s.click_at(c.rect);
                let right = match (c.slot.disable, option, &got) {
                    (0, 47 | 48, Some(Command::QueueUp { unit: u, num: 1 })) => *u == unit,
                    (0, 43, Some(Command::Scramble)) => true,
                    (0, 44, Some(Command::Buildmask { .. })) => true,
                    (0, 46, Some(Command::Recall)) => true,
                    (d, _, None) => d != 0,
                    _ => false,
                };
                *told.entry((option, c.slot.disable)).or_insert(0) += 1;
                if !right {
                    wrong.push(format!("age {age}, {ty:#x}, {:?}: {got:?}", c.slot));
                }
            }
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    println!("{told:?}");
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
}

/// A building of a posed selection: its type, whether it is finished, and
/// who is inside (0 nobody, 1 a Citizen, 2 a soldier).
type Member = (i32, bool, i32);

/// Every selection of [`every_selection_of_buildings_lays_the_original_s_cells`],
/// `tools/recomp/option_grid.py`'s input: each type alone in every age, held
/// and as a site; then the 559 groups of the pass of 2026-12-27
/// (`pass-1241/runner-12/group.py`), the first 366 on the packet's own
/// technologies.
fn selections(s: &mut Stage) -> String {
    let line = |state: &str, members: &[Member]| {
        let one = |&(t, a, i): &Member| format!(" {t:x}:{}:{i}", i32::from(a));
        format!("{state}{}\n", members.iter().map(one).collect::<String>())
    };
    let mut state = |age: i32, units: bool| {
        s.age(age);
        if !units {
            let sim = s.d.app.world.runner.sim_mut_for_a_test();
            for t in sim.tables.unit_types.iter().filter_map(|u| u.tree) {
                sim.tech[0].tech[t] = false;
            }
        }
        s.train_case().trim_end().to_owned()
    };
    let mut out = String::new();
    let alone =
        (0x19e..0x21f).filter(|t| ![LIBRARY, MARKET].contains(t) && !(0x1c4..0x208).contains(t));
    let alone = Vec::from_iter(alone);
    for age in 0..8 {
        let state = state(age, true);
        for &t in &alone {
            out += &line(&state, &[(t, true, 0)]);
            if [2, 6].contains(&age) {
                out += &line(&state, &[(t, true, 1)]);
                out += &line(&state, &[(t, true, 2)]);
            }
            if age == 3 && t == 0x1b7 {
                // The Militia's next, which a Tower adds twice.
                let (tower, bunker, camp) = ((t, true, 0), (0x1ba, true, 0), (BARRACKS, true, 0));
                out += &line(&state, &[tower, camp]);
                out += &line(&state, &[camp, tower]);
                out += &line(&state, &[tower, camp, camp]);
                out += &line(&state, &[tower, bunker, camp]);
            }
            if age == 6 {
                out += &line(&state, &[(t, false, 0)]);
                out += &line(&state, &[(t, false, 2)]);
            }
        }
    }
    // The packet's own: how many of each, and who holds somebody.
    let own = [
        (0x1a0, 2),
        (0x1a2, 2),
        (0x1a1, 3),
        (LIBRARY, 2),
        (UNIVERSITY, 1),
        (0x1a5, 3),
        (0x1b6, 1),
        (0x1ba, 2),
        (0x1ad, 3),
        (BARRACKS, 3),
        (0x1a3, 1),
        (MARKET, 3),
        (0x1af, 3),
        (0x208, 3),
        (0x19e, 2),
        (0x1bf, 3),
        (0x1b5, 3),
        (0x219, 1),
        (0x1be, 2),
        (0x1a7, 1),
    ];
    let of = |t: i32| {
        (
            t,
            true,
            if [UNIVERSITY, 0x1bf].contains(&t) {
                2
            } else {
                0
            },
        )
    };
    for (t, n) in own {
        for k in 2..=n {
            out += &line("own", &vec![of(t); k]);
        }
    }
    let kinds = own.iter().map(|o| o.0).filter(|&t| t != LIBRARY);
    let kinds = Vec::from_iter(kinds);
    for &a in &kinds {
        for &b in kinds.iter().filter(|&&b| b != a) {
            out += &line("own", &[of(a), of(b)]);
        }
    }
    let few = [UNIVERSITY, BARRACKS, 0x1ac, 0x1b7, 0x1bb, 0x1bf, 0x1b5];
    let many = [
        0x19e, 0x1a1, UNIVERSITY, 0x1a7, 0x1a8, 0x1a9, BARRACKS, 0x1ac, 0x1ad, 0x1ae, 0x1af, 0x1b0,
        0x1b2, LIBRARY, MARKET, 0x1b5, 0x1b6, 0x1b7, 0x1b8, 0x1b9, 0x1ba, 0x1bb, 0x1bc, 0x1bd,
        0x1be, 0x1bf, 0x208, 0x209,
    ];
    for (age, units, types) in [
        (2, true, &few[..]),
        (6, true, &many[..]),
        (6, false, &few[..]),
    ] {
        let state = state(age, units);
        for &t in types {
            out += &line(&state, &[(t, true, 0); 2]);
            out += &line(&state, &[(t, true, 0); 3]);
        }
    }
    let state = state(6, true);
    let two = [
        UNIVERSITY, 0x1a7, BARRACKS, 0x1ac, 0x1af, 0x1b0, LIBRARY, MARKET, 0x1b5, 0x1b6, 0x1b7,
        0x1ba, 0x1bb, 0x1be, 0x1bf,
    ];
    for a in two {
        for b in two {
            if a < b || [(0x1bb, BARRACKS), (0x1ac, BARRACKS)].contains(&(a, b)) {
                out += &line(&state, &[(a, true, 0), (b, true, 0)]);
            }
        }
    }
    for done in [true, false] {
        out += &line(&state, &[(BARRACKS, done, 0), (BARRACKS, !done, 0)]);
    }
    out
}

impl Stage {
    /// Slot 0's age, nation, technologies and lobby off one of the file's
    /// lines ([`Stage::train_case`]'s five words).
    fn pose_case(&mut self, words: &[&str]) {
        let n = |i: usize| words[i].parse::<i32>().expect("a number");
        let had: Vec<u8> = (0..words[2].len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&words[2][i..i + 2], 16).expect("hex"))
            .collect();
        let techs = &self.d.app.world.names.roster.techs;
        let techs = Vec::from_iter(techs.iter().map(|t| (Some(t.1), t.0)));
        let sim = self.d.app.world.runner.sim_mut_for_a_test();
        let units = sim.tables.unit_types.iter().map(|u| u.tree).zip(UNIT0..);
        let builds = sim.tables.build_types.iter().map(|b| b.tree).zip(BUILD0..);
        let p = &mut sim.tech[0];
        for (tree, ty) in units.chain(builds).chain(techs) {
            if let Some(t) = tree {
                p.tech[t] = had[ty as usize / 8] >> (ty % 8) & 1 != 0;
            }
        }
        (p.ages, p.tribe) = (n(0), n(1) as _);
        // The nation's powers are its own: `has_tribe_bonus` reads this alone.
        p.power = usize::try_from(n(1)).ok();
        sim.tables.setup.starting_age = n(3) as _;
        sim.tables.setup.ending = n(4) as _;
    }

    /// `members` standing and selected, on the stage's `bodies`.
    fn pose_group(&mut self, bodies: &[usize], members: &[Member]) {
        let units = [CITIZEN, SOLDIER].map(|t| self.placed[&t].o);
        let sim = self.d.app.world.runner.sim_mut_for_a_test();
        let units = units.map(|o| sim.unit_by_o(0, o).expect("placed"));
        let mut selection = Vec::new();
        for (&b, &(ty, active, inside)) in bodies.iter().zip(members) {
            let b = &mut sim.buildings[b];
            (b.ty, b.active) = (Some((ty - BUILD0) as usize), active);
            b.is_library = ty == LIBRARY;
            b.garrison = usize::try_from(inside - 1).map_or(vec![], |i| vec![units[i]]);
            selection.push(ObjId { who: 0, o: b.index });
        }
        self.d.app.input.building = true;
        self.d.app.input.selection = selection;
    }

    /// Slot 0's other Libraries are none of `get_first_library`'s.
    fn no_library_but(&mut self, bodies: &[usize]) {
        let sim = self.d.app.world.runner.sim_mut_for_a_test();
        for (i, b) in sim.buildings.iter_mut().enumerate() {
            b.is_library &= b.owner != 0 || bodies.contains(&i);
        }
    }

    /// `n` finished buildings of `ty`, selected together.
    fn plant_group(&mut self, ty: i32, n: usize) -> Vec<usize> {
        let bodies = Vec::from_iter((0..n).map(|_| {
            self.plant(ty);
            self.plain
        }));
        self.pose_group(&bodies, &vec![(ty, true, 0); n]);
        bodies
    }
}

/// **Every building's options, and a group's, are the original's grid**
/// (item 5696, `docs/CLIENT_INPUT.md` §158.4, §131.1): option, type,
/// `disable` and cell of each selection of [`selections`] against
/// `make_options` run whole on it (`tools/recomp/option_grid.py` on
/// run1164's packet, `~/ron-data/train-grid/run1164-every.tsv`).
#[test]
fn every_selection_of_buildings_lays_the_original_s_cells() {
    let Some(mut s) = medieval() else {
        return;
    };
    if let Some(path) = std::env::var_os("RON_OPTION_CASES") {
        std::fs::write(path, selections(&mut s)).expect("the cases' file");
    }
    let home = std::path::PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    let file = home.join("ron-data/train-grid/run1164-every.tsv");
    let Ok(text) = std::fs::read_to_string(file) else {
        println!("skipping: no ~/ron-data/train-grid/run1164-every.tsv");
        return;
    };
    let bodies = s.plant_group(BARRACKS, 3);
    let (mut count, mut more, mut wrong) = ([(0, 0); 2], 0, Vec::new());
    for run in text.split("# ").skip(1) {
        let mut lines = run.lines();
        let words: Vec<&str> = lines.next().expect("a head").split(' ').collect();
        let members = Vec::from_iter(words[5..].iter().map(|m| {
            let v = Vec::from_iter(m.split(':'));
            let ty = i32::from_str_radix(v[0], 16).expect("a type");
            (ty, v[1] == "1", v[2].parse().expect("who is inside"))
        }));
        let theirs = Vec::from_iter(lines.map(|l| {
            let v = Vec::from_iter(l.split('\t').map(|v| v.parse::<i32>().expect("a number")));
            assert_ne!(v[0], -1, "a run that did not return: {words:?}");
            Slot {
                option: v[0],
                ty: v[3],
                disable: v[4],
                grid: (v[1], v[2]),
            }
        }));
        s.pose_case(&words);
        s.pose_group(&bodies, &members);
        let mut ours = frame::laid_slots(&s.d.app.world, &s.d.app.input);
        let mut want = frame::slots::place(&theirs, (5, 4));
        let group = usize::from(members.len() > 1);
        if members.iter().all(|m| m.0 == LIBRARY) {
            // The Library's own window, whole (`window.py`'s run).
            let sim = s.d.app.world.runner.sim();
            want = frame::library::window(sim, &s.d.app.world.names.roster, 0);
            assert!(want.iter().all(frame::library::is_window));
        }
        let way_out =
            |c: &Slot| [input::OPTION_BACK_TO_WORK, input::OPTION_EJECT_ALL].contains(&c.option);
        more += group * usize::from(!theirs.iter().all(way_out));
        ours.sort_by_key(|c| (c.grid.1, c.grid.0));
        want.sort_by_key(|c| (c.grid.1, c.grid.0));
        count[group].0 += usize::from(ours == want);
        count[group].1 += 1;
        if ours != want {
            let but = |a: &[Slot], b: &[Slot]| {
                Vec::from_iter(a.iter().filter(|s| !b.contains(s)).copied())
            };
            let (more, less) = (but(&ours, &want), but(&want, &ours));
            wrong.push(format!(
                "age {}, {members:x?}: ours {more:?}, theirs {less:?}",
                words[0]
            ));
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    println!("OPTION_GRID {count:?}, {more} groups lay more than the way out");
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
    assert_eq!((count, more), OPTION_GRID);
}

/// **A posed nation has its own power and no other's** (item 5750, reader f's
/// f3): `TechTree::has_tribe_bonus` reads `power` alone, and the stage's leader
/// is a Nubian until [`Stage::pose_case`] says otherwise. No line of the files
/// lays an option by a nation's power, so the counts below do not ask it.
#[test]
fn a_posed_nation_has_its_own_powers() {
    let Some(mut s) = medieval() else {
        return;
    };
    let had = "00".repeat(0x60);
    for tribe in [4, 20, 9] {
        s.pose_case(&["3", &tribe.to_string(), &had, "0", "7"]);
        let sim = s.d.app.world.runner.sim();
        let (tree, setup) = (&sim.tables.tech_tree, &sim.tables.setup);
        let has = (0..24).filter(|&n| tree.has_tribe_bonus(setup, &sim.tech[0], n));
        assert_eq!(Vec::from_iter(has), [tribe], "tribe {tribe}");
    }
    let _ = std::fs::remove_dir_all(&s.saves);
}

/// ([(alike, of) alone, in a group], the groups that lay more than the way
/// out) of [`every_selection_of_buildings_lays_the_original_s_cells`].
const OPTION_GRID: ([(usize, usize); 2], usize) = ([(826, 826), (563, 563)], 278);

/// **Under a pick the bar is `CANCEL` alone, and the rally pick adds its
/// clear** (item 5698, `docs/CLIENT_INPUT.md` §163):
/// `SelectGroup::make_options@00716320` run whole on each selection with the
/// spot armed (`tools/recomp/pick_grid.py` on run1164's packet). A build page
/// stands whole under any pick, an ally's building keeps its way out, and a
/// Library in a city its own window.
#[test]
fn under_a_pick_the_bar_is_cancel_alone() {
    let Some(mut s) = medieval() else {
        return;
    };
    let cancel = Slot::typeless(input::OPTION_CANCEL, (4, 3));
    let clear = Slot::typeless(52, (0, 0));
    let slots = |s: &Stage| frame::laid_slots(&s.d.app.world, &s.d.app.input);
    let (mut count, mut wrong) = ([0; 2], Vec::new());
    let mut tell = |s: &mut Stage, what: String, picks: &[i32], keeps: bool| {
        let stood = slots(s);
        for &pick in picks {
            let i = &mut s.d.app.input;
            i.picking = Some(pick).filter(|&p| p != input::OPTION_GARRISON);
            i.garrisoning = pick == input::OPTION_GARRISON;
            let mut want = vec![cancel];
            if keeps {
                want.clone_from(&stood);
            } else if pick == input::OPTION_GATHER {
                want.insert(0, clear);
            }
            // Another's `CANCEL` is dark (item 5720).
            if !keeps && s.d.app.input.selection[0].who != 0 {
                want.iter_mut()
                    .for_each(|c| c.disable |= frame::slots::DARK);
            }
            let ours = slots(s);
            count[0] += usize::from(ours == want);
            count[1] += 1;
            if ours != want {
                wrong.push(format!("{what} under {pick}: {ours:?}"));
            }
            s.d.app.input.exec_no_option();
        }
        assert_eq!(slots(s), stood, "{what}: the pick gone, the bar as it was");
    };
    let picks = [
        input::OPTION_ATTACK_GROUND,
        input::OPTION_GATHER,
        input::OPTION_PING,
    ];
    let types = [BARRACKS, 0x1bf, 0x1b0, MARKET, input::MISSILE_SILO];
    for ty in types {
        s.plant(ty);
        tell(&mut s, format!("{ty:#x}"), &picks, false);
    }
    s.select(Sel::City);
    tell(&mut s, "a city".into(), &picks, false);
    let two = s.plant_group(BARRACKS, 2);
    tell(&mut s, "two Barracks".into(), &picks, false);
    s.pose_group(&two[..1], &[(BARRACKS, false, 0)]);
    tell(&mut s, "a site".into(), &picks, false);
    // The Library's own window hides the options' (read, §163.2).
    s.plant(LIBRARY);
    let city = s.d.app.world.runner.sim().buildings[s.capital].city;
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
    sim.buildings[s.plain].city = city;
    tell(&mut s, "a Library".into(), &[input::OPTION_PING], true);
    let picks = [
        input::OPTION_MOVE_TO,
        input::OPTION_GARRISON,
        input::OPTION_PING,
    ];
    for ty in [CITIZEN, 0x3a, SOLDIER] {
        s.select(Sel::Unit(ty));
        tell(&mut s, format!("unit {ty:#x}"), &picks, false);
    }
    s.select(Sel::Unit(CITIZEN));
    for page in [0, 2] {
        s.d.app.input.page = Some(page);
        tell(&mut s, format!("page {page}"), &picks, true);
    }
    s.d.app.input.page = None;
    let other = s.placed[&SOLDIER];
    s.d.app.input.selection.push(other);
    tell(&mut s, "a group".into(), &picks, false);
    // Another slot's, with one of the seat's own inside it.
    let u = s.placed[&SOLDIER].o;
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
    let u = sim.unit_by_o(0, u).expect("the soldier");
    let theirs = |b: &sim::Building| b.owner == 1 && b.alive;
    let b = sim.buildings.iter().position(theirs).expect("slot 1's");
    sim.buildings[b].garrison = vec![u];
    let o = sim.buildings[b].index;
    s.d.app.input.building = true;
    s.d.app.input.selection = vec![ObjId { who: 1, o }];
    for ally in [true, false] {
        let sim = s.d.app.world.runner.sim_mut_for_a_test();
        (sim.leaders.allied[0][1], sim.leaders.allied[1][0]) = (ally, ally);
        tell(&mut s, format!("ally {ally}"), &[input::OPTION_PING], ally);
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    println!("PICK_GRID {count:?}");
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
    assert_eq!(count, PICK_GRID);
}

/// [bars alike, bars] of [`under_a_pick_the_bar_is_cancel_alone`].
const PICK_GRID: [usize; 2] = [45, 45];

/// `gather_point(−1, −1, 0, 0)` on slot 0's building 2000, as the cell's
/// press writes it (`Options::exec(52, −1, 0)`, run on slot 1's Barracks).
const CLEARED: &str = "000100d00716ffffffffffffffff0000000000000000";

/// **The two cells under a pick act, and nothing else of the window does**
/// (item 5698, `docs/CLIENT_INPUT.md` §163.3), pressed through the window:
/// `CLEAR_GATHER` clears the rally point and spends the pick, `CANCEL` drops
/// it and keeps the selection, and a press where a cell stood sends nothing
/// and leaves the pick armed.
#[test]
fn the_cells_under_a_pick_act() {
    let Some(mut s) = medieval() else {
        return;
    };
    let cell = |s: &Stage, option: i32| {
        let mut all = s.cells().into_iter();
        let of = all.find(|c| c.slot.option == option);
        of.map(|c| c.rect)
    };
    let mut ms = 100;
    for ty in [BARRACKS, 0x1bf, MARKET, 0x19e] {
        if ty == 0x19e {
            s.plain = s.capital;
            s.select(Sel::City);
        } else {
            s.plant(ty);
        }
        let what = format!("{ty:#x}");
        let b = s.plain;
        let sim = s.d.app.world.runner.sim_mut_for_a_test();
        let pos = sim.buildings[b].pos;
        sim.buildings[b].gather = vec![sim::cities::rally::GatherPoint { pos, action: 0 }];
        let o = sim.buildings[b].index;
        let stood = s.cells();
        let arm = |s: &mut Stage| {
            let rally = cell(s, input::OPTION_GATHER).expect("the rally cell");
            assert_eq!(s.click_at(rally), None, "{what}");
            assert_eq!(s.d.app.input.picking, Some(input::OPTION_GATHER), "{what}");
        };
        arm(&mut s);
        let under = s.cells();
        let gone = stood.iter().filter(|c| {
            let meet = |u: &hud::Cell| meets(u.rect, c.rect);
            !under.iter().any(meet)
        });
        let gone = Vec::from_iter(gone.map(|c| c.rect));
        assert!(!gone.is_empty(), "{what}: a cell's place");
        for r in gone {
            assert_eq!(s.click_at(r), None, "{what}: where a cell stood");
            assert_eq!(s.d.app.input.picking, Some(input::OPTION_GATHER), "{what}");
        }
        let cancel = cell(&s, input::OPTION_CANCEL).expect("CANCEL");
        assert_eq!(s.click_at(cancel), None, "{what}");
        assert_eq!(s.d.app.input.picking, None, "{what}: the pick dropped");
        assert_eq!(s.cells(), stood, "{what}: the bar as it was");
        arm(&mut s);
        s.d.app.input.sent = Default::default();
        let n = s.d.app.minted.len();
        let clear = cell(&s, frame::slots::OPTION_CLEAR_GATHER).expect("the clear");
        assert!(s.click_at(clear).is_some(), "{what}");
        assert_eq!(s.d.app.input.picking, None, "{what}: the pick is spent");
        let got = rondata::commands::encode(&s.d.app.minted[n].2);
        let mut want = super::six::bytes(CLEARED);
        want[3..5].copy_from_slice(&o.to_le_bytes());
        assert_eq!(got, want, "{what}");
        for _ in 0..40 {
            ms += 67;
            s.d.tick(ms);
        }
        let left = &s.d.app.world.runner.sim().buildings[b].gather;
        assert!(left.is_empty(), "{what}: {left:?}");
    }
    // A unit's: the Move pick's own cell is gone under it, and CANCEL drops it.
    s.select(Sel::Unit(SOLDIER));
    let stood = s.cells();
    let go = cell(&s, input::OPTION_MOVE_TO).expect("the Move cell");
    for _ in 0..2 {
        assert_eq!(s.click_at(go), None);
        assert_eq!(s.d.app.input.picking, Some(input::OPTION_MOVE_TO));
    }
    let halt = stood.iter().find(|c| c.slot.option == input::OPTION_HALT);
    assert_eq!(s.click_at(halt.expect("the Halt cell").rect), None);
    let cancel = cell(&s, input::OPTION_CANCEL).expect("CANCEL");
    assert_eq!(s.click_at(cancel), None);
    assert_eq!(s.d.app.input.picking, None);
    assert_eq!(s.cells(), stood);
    // A build page stands under the ping's pick, and its turn drops it.
    s.select(Sel::Unit(CITIZEN));
    s.d.app.input.page = Some(0);
    s.d.app.input.picking = Some(input::OPTION_PING);
    let next = cell(&s, input::OPTION_NEXT).expect("NEXT");
    assert_eq!(s.click_at(next), None);
    let i = &s.d.app.input;
    assert_eq!((i.page, i.picking), (Some(1), None));
    let _ = std::fs::remove_dir_all(&s.saves);
}

/// **A captured city's bar is its rally point and its ways out** (item 5710,
/// `docs/CLIENT_INPUT.md` §145.6): `IFaceMain::update_visibility@00809980`
/// then the window's own, run whole on run1164's packet with the city's race
/// poked to another's, or the building's city to none, and here the cells it
/// laid. A Barracks and an Airbase are exempt; a Market's sales stand over
/// what is left; a Library's window has no button; two captured cities pass
/// the filter and lay `OPTION_ASSIMILATE`.
#[test]
fn a_captured_city_s_bar_is_the_ways_out() {
    const TEMPLE: i32 = 0x1b5;
    const SENATE: i32 = 0x1b6;
    const AIRBASE: i32 = 0x1bf;
    const ASSIMILATE: i32 = frame::slots::OPTION_ASSIMILATE;
    let Some(mut s) = medieval() else {
        return;
    };
    s.age(6);
    // The packet's Market sells all four goods.
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
    for g in [0, 1, 4, 5] {
        sim.economy.holdings[0].available[g] = true;
    }
    sim.economy.ledgers[0].bucket = [10_000; 6];
    let of = |option: i32, grid| Slot::typeless(option, grid);
    let gather = || vec![of(input::OPTION_GATHER, (3, 3))];
    let eject = || vec![of(input::OPTION_EJECT_ALL, (2, 3))];
    let laid = |s: &Stage| {
        let mut v = frame::laid_slots(&s.d.app.world, &s.d.app.input);
        v.sort_by_key(|c| (c.grid.1, c.grid.0));
        v
    };
    let race = |s: &mut Stage, bodies: &[usize], race: u8| {
        let sim = s.d.app.world.runner.sim_mut_for_a_test();
        for &b in bodies {
            let c = sim.buildings[b].city.expect("in a city");
            sim.cities.cities[c].race = Some(race);
        }
    };
    let (mut rows, mut wrong) = (0, Vec::new());
    let mut tell = |what: String, ours: Vec<Slot>, want: Vec<Slot>| {
        rows += 1;
        if ours != want {
            wrong.push(format!("{what}: ours {ours:?}, theirs {want:?}"));
        }
    };
    // What stands in the capital, by its type, finished and held; `None` for
    // the bar it lays whole.
    let sales = [(60, 2), (57, 3)].into_iter().flat_map(|(option, y)| {
        [(0, 1), (1, 2), (4, 3), (5, 4)].map(|(ty, x)| Slot {
            ty,
            ..of(option, (x, y))
        })
    });
    let sales = Vec::from_iter(sales);
    let by_type: [(i32, bool, i32, Option<Vec<Slot>>); 11] = [
        (UNIVERSITY, true, 2, Some(eject())),
        (UNIVERSITY, false, 0, Some(vec![])),
        (TEMPLE, true, 0, Some(vec![])),
        (SENATE, true, 0, Some(gather())),
        (SENATE, false, 0, Some(gather())),
        (LIBRARY, true, 0, Some(vec![])),
        (MARKET, true, 0, Some(sales.clone())),
        (MARKET, true, 2, Some(sales)),
        (
            MARKET,
            false,
            0,
            Some(vec![of(input::OPTION_GATHER, (4, 3))]),
        ),
        (BARRACKS, true, 0, None),
        (AIRBASE, true, 0, None),
    ];
    let capital = s.capital;
    let city = s.d.app.world.runner.sim().buildings[capital].city;
    for (ty, active, inside, want) in by_type {
        s.plant(ty);
        let body = s.plain;
        s.pose_group(&[body], &[(ty, active, inside)]);
        let pose = |s: &mut Stage, city: Option<usize>, by: u8| {
            race(s, &[capital], by);
            let sim = s.d.app.world.runner.sim_mut_for_a_test();
            sim.buildings[body].city = city;
        };
        pose(&mut s, city, 0);
        let whole = laid(&s);
        let want = want.unwrap_or_else(|| whole.clone());
        pose(&mut s, city, 1);
        let what = format!("{ty:#x}, finished {active}, inside {inside}");
        tell(format!("{what}, captured"), laid(&s), want.clone());
        if active {
            pose(&mut s, None, 0);
            tell(format!("{what}, in no city"), laid(&s), want);
            s.d.app.input.picking = Some(input::OPTION_ATTACK_GROUND);
            pose(&mut s, city, 1);
            let exempt = [BARRACKS, AIRBASE].contains(&ty);
            let cancel = exempt.then(|| of(input::OPTION_CANCEL, (4, 3)));
            let cancel = Vec::from_iter(cancel);
            tell(format!("{what}, captured, a pick"), laid(&s), cancel);
            s.d.app.input.exec_no_option();
        }
    }
    // The city itself, empty, held, a site, under two picks.
    s.select(Sel::City);
    race(&mut s, &[capital], 0);
    assert!(laid(&s).len() > 3, "a whole city's: {:?}", laid(&s));
    race(&mut s, &[capital], 1);
    tell("a city".into(), laid(&s), gather());
    for pick in [input::OPTION_GATHER, input::OPTION_ATTACK_GROUND] {
        s.d.app.input.picking = Some(pick);
        tell(format!("a city under {pick}"), laid(&s), vec![]);
        s.d.app.input.exec_no_option();
    }
    let soldier = s.placed[&SOLDIER].o;
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
    let soldier = sim.unit_by_o(0, soldier).expect("placed");
    sim.buildings[capital].garrison = vec![soldier];
    let both = Vec::from_iter(eject().into_iter().chain(gather()));
    tell("a city, held".into(), laid(&s), both);
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
    sim.buildings[capital].garrison.clear();
    sim.buildings[capital].active = false;
    tell("a city's site".into(), laid(&s), gather());
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
    sim.buildings[capital].active = true;
    // Two cities pass the filter; one captured of the two lays no 193.
    let two = s.plant_group(0x1a0, 2);
    let train = |disable: i32| Slot {
        ty: CITIZEN,
        disable,
        ..of(input::OPTION_TRAIN, (0, 0))
    };
    let point = gather()[0];
    race(&mut s, &two, 0);
    tell("two cities".into(), laid(&s), vec![train(0), point]);
    race(&mut s, &two[..1], 1);
    tell("two, one captured".into(), laid(&s), vec![train(0), point]);
    race(&mut s, &two, 1);
    let want = vec![train(2), of(ASSIMILATE, (1, 0)), point];
    tell("two captured".into(), laid(&s), want);
    let cancel = of(input::OPTION_CANCEL, (4, 3));
    for (pick, want) in [
        (
            input::OPTION_GATHER,
            vec![of(52, (0, 0)), of(ASSIMILATE, (1, 0)), cancel],
        ),
        (
            input::OPTION_ATTACK_GROUND,
            vec![of(ASSIMILATE, (0, 0)), cancel],
        ),
    ] {
        s.d.app.input.picking = Some(pick);
        tell(format!("two captured under {pick}"), laid(&s), want);
        s.d.app.input.exec_no_option();
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    println!("CAPTURED_BARS {} of {rows}", rows - wrong.len());
    assert!(
        wrong.is_empty(),
        "{} of {rows}:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// One bar of `run1164-another.tsv`: `option(type)@x,y`, a `*` for a greyed
/// add, `-` for none.
fn told_bar(text: &str) -> Vec<Slot> {
    let adds = text.split(' ').filter(|w| *w != "-");
    Vec::from_iter(adds.map(|w| {
        let (add, cell) = w.split_once('@').expect("an add and its cell");
        let (x, y) = cell.trim_end_matches('*').split_once(',').expect("x,y");
        let n = |v: &str| v.parse::<i32>().expect("a number");
        let (option, ty) = match add.trim_end_matches(')').split_once("(0x") {
            Some((o, t)) => (n(o), i32::from_str_radix(t, 16).expect("a type")),
            None => (n(add), -1),
        };
        Slot {
            option,
            ty,
            disable: i32::from(w.ends_with('*')),
            grid: (n(x), n(y)),
        }
    }))
}

/// `run1164-another.tsv` says a greyed add and not by how much.
fn greyed(mut laid: Vec<Slot>) -> Vec<Slot> {
    use frame::slots::DARK;
    for s in &mut laid {
        s.disable = s.disable & DARK | i32::from(s.disable & !DARK != 0);
    }
    laid
}

/// **An infiltrated building, and one that holds the console's own, lays its
/// owner's bar, dark; and any other's once the game is decided** (item 5720,
/// `docs/CLIENT_INPUT.md` §158.4): `SelectGroup::make_options@00716320` run
/// whole from another's seat on every lone building of
/// `run1164-every.tsv` (`~/ron-data/train-grid/run1164-another.tsv`), eleven
/// poses of the building's `infiltrated`, its garrison and the two stances;
/// and with the decided bit on the 177 finished, empty ones of three ages.
/// Every button is dark but an ally's `EJECT_ALL`, and a dark one's press
/// sends nothing (`window5696a.txt`).
#[test]
fn an_infiltrated_building_lays_its_owner_s_cells_dark() {
    use frame::slots::DARK;
    let Some(mut s) = medieval() else {
        return;
    };
    let home = std::path::PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    let read = |f| std::fs::read_to_string(home.join("ron-data/train-grid").join(f));
    let (Ok(every), Ok(another)) = (read("run1164-every.tsv"), read("run1164-another.tsv")) else {
        println!("skipping: no ~/ron-data/train-grid/run1164-another.tsv");
        return;
    };
    let heads = every.lines().filter_map(|l| l.strip_prefix("# "));
    let heads = heads.map(|l| Vec::from_iter(l.split(' ')));
    let mut heads = heads.filter(|w| w.len() == 6);
    let body = s.plant_group(BARRACKS, 1)[0];
    // The seat's own two, to stand inside it.
    let at = s.d.app.world.runner.sim().buildings[s.capital].pos;
    let own = [CITIZEN, HEAVY].map(|t| {
        let sim = s.d.app.world.runner.sim_mut_for_a_test();
        let at = sim::Pos::new(at.x, at.y + 2_000);
        sim.init_unit(1, (t - UNIT0) as usize, at)
    });
    s.d.app.input.player = 1;
    let (mut count, mut lit, mut pressed) = ([(0, 0, 0); 3], 0, 0);
    let (mut wrong, mut decided) = (Vec::new(), std::collections::BTreeSet::new());
    let mut head = Vec::new();
    for line in another.lines() {
        let row = Vec::from_iter(line.split('\t'));
        let [age, ty, active, _, what, how, bar, "="] = row[..] else {
            panic!("a row as predicted: {line}");
        };
        if (what, how) == ("infiltrated", "war") {
            head = heads.next().expect("a head to each");
            s.pose_case(&head);
        }
        assert!(head[0] == age && head[5].starts_with(&format!("{ty}:{active}:")));
        let ti = i32::from_str_radix(ty, 16).expect("a type");
        s.pose_group(&[body], &[(ti, active == "1", 0)]);
        let sim = s.d.app.world.runner.sim_mut_for_a_test();
        let b = &mut sim.buildings[body];
        b.infiltrated = match what {
            "infiltrated by another alone" => 4,
            _ if what.contains("infiltrated") => 2,
            _ => 0,
        };
        b.garrison = match what.split(',').next() {
            Some("own Citizen") => vec![own[0]],
            Some("own soldier") => vec![own[1]],
            _ => vec![],
        };
        let (mine, theirs) = match how {
            "allied" => (true, true),
            "half allied, mine" => (true, false),
            "half allied, theirs" => (false, true),
            _ => (false, false),
        };
        sim.leaders.allied[1][0] = mine;
        sim.leaders.allied[0][1] = theirs;
        let mut compare = |s: &mut Stage, k: usize, bar: &str, what: &str| {
            let mut ours = greyed(frame::laid_slots(&s.d.app.world, &s.d.app.input));
            let mut want = frame::slots::place(&told_bar(bar), (5, 4));
            for c in &mut want {
                c.disable |= if how == "allied" { 0 } else { DARK };
            }
            ours.sort_by_key(|c| (c.grid.1, c.grid.0));
            want.sort_by_key(|c| (c.grid.1, c.grid.0));
            count[k].0 += usize::from(ours == want);
            count[k].1 += 1;
            count[k].2 += usize::from(!want.is_empty());
            if ours != want {
                wrong.push(format!(
                    "age {age}, {ty}:{active}, {what}, {how}: ours {ours:?}, theirs {want:?}"
                ));
            }
            if age != "6" {
                return;
            }
            // Each button pressed: only an ally's way out sends.
            let cells = s.cells().into_iter();
            let on = |c: &hud::Cell| want.contains(&greyed(vec![c.slot])[0]);
            for c in Vec::from_iter(cells.filter(on)) {
                let sent = s.click_at(c.rect).is_some();
                pressed += 1;
                lit += usize::from(sent);
                if sent != (how == "allied") || s.d.app.input.armed() {
                    wrong.push(format!("{ty}:{active}, {what}, {how}: {:?} acts", c.slot));
                    s.d.app.input.exec_no_option();
                }
            }
        };
        let k = usize::from((what, how) != ("infiltrated", "war"));
        compare(&mut s, k, bar, what);
        let empty = k == 0 && head[5].ends_with(":1:0") && ["0", "2", "6"].contains(&age);
        if empty && decided.insert((age, ty)) {
            let sim = s.d.app.world.runner.sim_mut_for_a_test();
            sim.buildings[body].infiltrated = 0;
            sim.leaders.victory_checked = true;
            compare(&mut s, 2, bar, "decided");
            let sim = s.d.app.world.runner.sim_mut_for_a_test();
            sim.leaders.victory_checked = false;
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    println!("ANOTHERS_BAR {count:?}, {pressed} pressed, {lit} sent");
    let first = wrong[..wrong.len().min(12)].join("\n");
    assert!(wrong.is_empty(), "{}:\n{first}", wrong.len());
    assert_eq!((count, pressed, lit), ANOTHERS_BAR);
}

/// ([(alike, of, with a button)] infiltrated at war, the other ten poses and
/// decided; the buttons pressed, and how many sent) of
/// [`an_infiltrated_building_lays_its_owner_s_cells_dark`].
const ANOTHERS_BAR: ([(usize, usize, usize); 3], usize, usize) = (
    [(826, 826, 485), (3481, 3481, 2584), (177, 177, 108)],
    2111,
    118,
);

/// What [`another_s_selection_lays_its_bar_where_the_original_does`] expects.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Lays {
    Bare,
    /// The owner's own bar of the same pose, dark.
    Whole,
    /// `EJECT_ALL` alone, live.
    Out,
    /// `CANCEL`, and with `true` `CLEAR_GATHER` ahead of it, dark.
    Picked(bool),
}

/// **What lays another's bar, and what lays none** (item 5720,
/// `docs/CLIENT_INPUT.md` §158.4): units, groups, Libraries, a Market and
/// the bars under a pick, each selection run on run1164's packet from the
/// other seat (`pass-1242/runner-6/r5720.py`, `r5720b.py`, `r5720c.py`,
/// `r5720d.py`, `r5720f.py`, `r5720l.py`), and its buttons pressed.
#[test]
fn another_s_selection_lays_its_bar_where_the_original_does() {
    use Lays::{Bare, Out, Picked, Whole};
    use frame::slots::DARK;
    let Some(mut s) = medieval() else {
        return;
    };
    s.age(6);
    // The packet's Market sells all four goods.
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
    for g in [0, 1, 4, 5] {
        sim.economy.holdings[0].available[g] = true;
    }
    sim.economy.ledgers[0].bucket = [10_000; 6];
    let at = sim.buildings[s.capital].pos;
    let at = sim::Pos::new(at.x, at.y + 2_000);
    let own = [CITIZEN, HEAVY].map(|t| sim.init_unit(1, (t - UNIT0) as usize, at));
    let units = [CITIZEN, SOLDIER].map(|t| s.placed[&t].o);
    let bodies = s.plant_group(BARRACKS, 2);
    // The run's Library is its leader's first, 2005 (item 5731).
    s.no_library_but(&bodies);
    let stand = [0, 1].map(|b| s.d.app.world.runner.sim().buildings[bodies[b]].index);
    let laid = |s: &mut Stage, seat: u8| {
        s.d.app.input.player = seat;
        let mut v = frame::laid_slots(&s.d.app.world, &s.d.app.input);
        v.sort_by_key(|c| (c.grid.1, c.grid.0));
        v
    };
    let (rally, spot) = (Some(input::OPTION_GATHER), Some(input::OPTION_PING));
    let bit = 2;
    // Units by their place in `units`, or buildings of a type; then the marks,
    // whether the first holds one of the seat's own, allied both ways,
    // decided, the pick, and what the original laid.
    type Row = (&'static [i32], u8, bool, bool, bool, Option<i32>, Lays);
    let (one, two): (&[i32], &[i32]) = (&[BARRACKS], &[BARRACKS, BARRACKS]);
    let rows: [Row; 45] = [
        (&[0], 0, false, false, false, None, Bare),
        (&[1], 0, false, false, false, None, Bare),
        (&[0, 1], 0, false, false, false, None, Bare),
        (&[0], 0, false, true, false, None, Bare),
        (&[1], 0, false, true, false, None, Bare),
        (&[0, 1], 0, false, true, false, None, Bare),
        (&[0], bit, false, false, false, None, Whole),
        (&[1], bit, false, false, false, None, Whole),
        (&[0], bit, false, true, false, None, Whole),
        (&[0], 4, false, false, false, None, Bare),
        (&[0, 1], bit, false, false, false, None, Bare),
        (&[0], 0, false, false, true, None, Whole),
        (&[1], 0, false, false, true, None, Whole),
        (&[0, 1], 0, false, false, true, None, Whole),
        (&[0], 0, false, true, true, None, Whole),
        (&[1], 0, false, true, true, None, Whole),
        (&[0, 1], 0, false, true, true, None, Whole),
        (&[0], bit, false, false, false, spot, Picked(false)),
        (&[0], 0, false, false, false, spot, Bare),
        (&[0], 0, false, true, true, spot, Picked(false)),
        (one, 0, false, false, false, None, Bare),
        (one, 0, false, true, false, None, Bare),
        (one, bit, false, true, false, None, Bare),
        (one, 0, false, false, true, None, Whole),
        (one, 0, false, true, true, None, Bare),
        (one, 0, true, true, true, None, Out),
        (two, 0, false, false, false, None, Bare),
        (two, bit, false, false, false, None, Bare),
        (two, 0, false, false, true, None, Whole),
        (two, 0, true, false, true, None, Whole),
        (two, 0, false, true, true, None, Bare),
        (two, 0, true, true, true, None, Bare),
        (one, bit, false, false, false, rally, Picked(true)),
        (one, 0, true, false, false, rally, Picked(true)),
        (one, 0, true, true, false, rally, Out),
        (one, 0, false, false, true, rally, Picked(true)),
        (one, bit, false, false, false, spot, Picked(false)),
        (one, 0, true, true, false, spot, Out),
        (&[LIBRARY], 0, false, false, false, None, Bare),
        (&[LIBRARY], bit, false, false, false, None, Whole),
        (&[LIBRARY], 0, false, true, false, None, Whole),
        (&[LIBRARY], 0, true, true, false, None, Whole),
        (&[LIBRARY], 0, true, false, true, None, Whole),
        (&[LIBRARY, LIBRARY], 0, false, false, true, None, Whole),
        (&[MARKET], bit, false, false, false, None, Whole),
    ];
    let (mut alike, mut sent, mut pressed) = (0, 0, 0);
    let mut wrong = Vec::new();
    for row in &rows {
        let (of, marks, holds, allied, decided, pick, want) = *row;
        let unit = of[0] < 2;
        if !unit {
            s.pose_group(&bodies, &Vec::from_iter(of.iter().map(|&t| (t, true, 0))));
        }
        let os = of.iter().enumerate();
        let os = os.map(|(k, &t)| if unit { units[t as usize] } else { stand[k] });
        s.d.app.input.selection = os.map(|o| ObjId { who: 0, o }).collect();
        s.d.app.input.building = !unit;
        let sim = s.d.app.world.runner.sim_mut_for_a_test();
        for u in sim.units.iter_mut().filter(|u| u.owner == 0) {
            u.infiltrated = if units.contains(&u.index) { marks } else { 0 };
        }
        for &b in &bodies {
            sim.buildings[b].infiltrated = marks;
            sim.buildings[b].garrison.clear();
        }
        if holds {
            sim.buildings[bodies[0]].garrison = vec![own[1]];
        }
        (sim.leaders.allied[1][0], sim.leaders.allied[0][1]) = (allied, allied);
        sim.leaders.victory_checked = decided;
        let mut whole = laid(&mut s, 0);
        assert!(!whole.is_empty(), "the owner's: {row:?}");
        whole.iter_mut().for_each(|c| c.disable |= DARK);
        s.d.app.input.picking = pick;
        let dark = |option, grid| Slot {
            disable: DARK,
            ..Slot::typeless(option, grid)
        };
        let cancel = dark(input::OPTION_CANCEL, (4, 3));
        let expected = match want {
            Bare => vec![],
            Whole => whole,
            Out => vec![Slot::typeless(input::OPTION_EJECT_ALL, (2, 3))],
            Picked(false) => vec![cancel],
            Picked(true) => vec![dark(frame::slots::OPTION_CLEAR_GATHER, (0, 0)), cancel],
        };
        let ours = laid(&mut s, 1);
        let mut same = ours == expected;
        // Each button pressed: an ally's way out alone sends, and once the
        // game is decided not that; a dark one leaves the pick standing.
        for c in s.cells() {
            if expected.contains(&c.slot) {
                let mint = s.click_at(c.rect).is_some();
                (pressed, sent) = (pressed + 1, sent + usize::from(mint));
                let stands = want == Out || s.d.app.input.picking == pick;
                same &= mint == (want == Out && !decided) && stands;
            }
        }
        s.d.app.input.exec_no_option();
        alike += usize::from(same);
        if !same {
            wrong.push(format!("{row:?}: ours {ours:?}, theirs {expected:?}"));
        }
    }
    // Another's transport, neither marked nor decided, with a Citizen of the
    // seat's own aboard, by its type: the buttons of the run (`r5720f.py`).
    let ferries: [(i32, &[i32]); 3] = [
        (0x13e, &[9, 0, 1, 2, 3, 32, 25]),
        (0x140, &[9, 0, 1, 2, 3, 32, 33, 14, 25]),
        (CITIZEN, &[9, 10, 27, 0, 1, 2, 3, 33, 14, 25, 26]),
    ];
    s.d.app.input.selection = vec![ObjId {
        who: 0,
        o: units[0],
    }];
    s.d.app.input.building = false;
    for (ty, theirs) in ferries {
        for (aboard, allied) in [(false, false), (true, false), (true, true)] {
            let sim = s.d.app.world.runner.sim_mut_for_a_test();
            sim.leaders.victory_checked = false;
            (sim.leaders.allied[1][0], sim.leaders.allied[0][1]) = (allied, allied);
            let u = sim.unit_by_o(0, units[0]).expect("it");
            (sim.units[u].ty, sim.units[u].infiltrated) = (Some((ty - UNIT0) as usize), 0);
            sim.units[own[0]].inside_unit = aboard.then_some(u);
            let mut ours = laid(&mut s, 1);
            let dark = ours.iter().all(|c| c.disable & DARK != 0);
            // A craft's cell is by the type and what it may cast.
            ours.retain(|c| c.option != input::OPTION_SPELL);
            let ours = Vec::from_iter(ours.iter().map(|c| c.option));
            let mut theirs = if aboard { theirs.to_vec() } else { vec![] };
            let (mut a, _) = (ours.clone(), theirs.sort_unstable());
            a.sort_unstable();
            if a != theirs || !dark {
                wrong.push(format!(
                    "{ty:#x}, {aboard}, {allied}: {ours:?}, dark {dark}"
                ));
            }
        }
    }
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
    sim.units[own[0]].inside_unit = None;
    // A Library that shows nothing and holds the seat's own: its adds in the
    // ordinary window, eight ages, finished and not.
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
    sim.leaders.victory_checked = false;
    (sim.leaders.allied[1][0], sim.leaders.allied[0][1]) = (false, false);
    let home = std::path::PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    let file = home.join("ron-data/train-grid/run1164-library.tsv");
    let text = std::fs::read_to_string(file).unwrap_or_default();
    if text.is_empty() {
        println!("skipping: no ~/ron-data/train-grid/run1164-library.tsv");
    }
    let (mut libraries, lines) = (0, text.lines().count());
    for line in text.lines() {
        let fields = Vec::from_iter(line.split('\t'));
        let words = Vec::from_iter(fields[0].split(' '));
        s.pose_case(&words);
        // The packet's leader's count, which the age's quota asks and no
        // head poses (`r5720e.py`).
        s.d.app.world.runner.sim_mut_for_a_test().tech[0].epochs = 16;
        let done = words[5].starts_with("1b3:1:");
        s.pose_group(&bodies[..1], &[(LIBRARY, done, 0)]);
        let sim = s.d.app.world.runner.sim_mut_for_a_test();
        let b = &mut sim.buildings[bodies[0]];
        let inside = own[usize::from(words[5].ends_with('2'))];
        (b.infiltrated, b.garrison) = (0, vec![inside]);
        let mut want = frame::slots::place(&told_bar(fields[1]), (5, 4));
        want.iter_mut().for_each(|c| c.disable |= DARK);
        want.sort_by_key(|c| (c.grid.1, c.grid.0));
        let ours = greyed(laid(&mut s, 1));
        libraries += usize::from(ours == want);
        if ours != want {
            let what = &words[5];
            wrong.push(format!(
                "age {}, {what}: ours {ours:?}, theirs {want:?}",
                words[0]
            ));
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    println!(
        "ANOTHERS_SELECTIONS {alike} of 45, {pressed} pressed, {sent} sent; Libraries {libraries} of {lines}"
    );
    let first = wrong[..wrong.len().min(20)].join("\n");
    assert!(wrong.is_empty(), "{}:\n{first}", wrong.len());
    assert_eq!((alike, pressed, sent), (45, 319, 2));
    assert_eq!(libraries, lines);
}

/// Slot 0's leader without the Nubians' power, slot 0's Market, finished and
/// selected, from its own seat.
fn a_market(s: &mut Stage) -> usize {
    s.age(6);
    let body = s.plant_group(MARKET, 1)[0];
    // The packet's Market sells all four goods.
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
    for g in [0, 1, 4, 5] {
        sim.economy.holdings[0].available[g] = true;
    }
    sim.economy.ledgers[0].bucket = [10_000; 6];
    sim.tech[0].power = None;
    body
}

/// The cells of the bar, row by row.
fn cells_laid(s: &Stage) -> Vec<Slot> {
    let mut v = frame::laid_slots(&s.d.app.world, &s.d.app.input);
    v.sort_by_key(|c| (c.grid.1, c.grid.0));
    v
}

/// How many of them are sales.
fn sales_laid(s: &Stage) -> usize {
    let sale =
        |c: &&Slot| [frame::slots::OPTION_SELL, frame::slots::OPTION_BUY].contains(&c.option);
    cells_laid(s).iter().filter(sale).count()
}

/// **A Market sells for whoever holds Coinage** (item 5731): `make_options`
/// asks the tribe bonus 4 or `has_preq(BUY_SELL)`, whose one prerequisite is
/// Coinage. The leader's own, and the same Market marked, from another seat.
#[test]
fn a_market_sells_for_a_leader_who_holds_coinage() {
    let Some(mut s) = medieval() else {
        return;
    };
    let body = a_market(&mut s);
    let coinage = {
        let techs = &s.d.app.world.names.roster.techs;
        // `BUY_SELL` is a bonus, and none of these.
        assert!(techs.iter().all(|t| t.0 != 0x2ad));
        techs.iter().find(|t| t.0 == 0x22f).expect("Coinage").1
    };
    let mut laid = Vec::new();
    for (power, had) in [(None, true), (None, false), (Some(4), false)] {
        let sim = s.d.app.world.runner.sim_mut_for_a_test();
        sim.tech[0].power = power;
        sim.tech[0].tech[coinage] = had;
        sim.buildings[body].infiltrated = 2;
        for seat in [0, 1] {
            s.d.app.input.player = seat;
            laid.push(sales_laid(&s));
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    assert_eq!(laid, [8, 8, 0, 0, 8, 8]);
}

/// **A Market with no sales says why** (item 5755, `docs/CLIENT_INPUT.md`
/// §145.6): the window's sales laid and its writing, for slot 0's Market.
/// Every row is a run of `IFaceMain::update_visibility@00809980`, the
/// window's own setup and `IFaceMarket::on_redraw@00812d20` on run1164's
/// Market 2018 (`pass-1244/runner-6/mktext.py` and `sales.py`,
/// `gates/item-5755/line5755.py`).
#[test]
fn a_market_says_why_it_does_not_sell() {
    use frame::market::Says;
    const NEED: &str = "Need Commerce Level 2 To Buy/Sell Resources";
    let Some(mut s) = medieval() else {
        return;
    };
    let body = a_market(&mut s);
    let techs = &s.d.app.world.names.roster.techs;
    let coinage = techs.iter().find(|t| t.0 == 0x22f).expect("Coinage").1;
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
    let city = sim.buildings[body].city.expect("in a city");
    let race = sim.cities.cities[city].race;
    // `get_nuke_embargo`: the stamp, the base's 900 frames, less the frame.
    let stamp = |frames: i64, now: i64| match frames {
        0 => 0,
        n => now - 900 + n,
    };
    let line = |l: &str| Says::Line(l.into());
    let (owner, other) = (0, 1);
    // The seat, the state; for (Coinage held, the embargo's frames), the
    // sales laid and what the window writes.
    type Row<'a> = (&'a str, u8, [(bool, i64, usize, Says); 3]);
    let row = |n: usize, labels: Says, need: Says, embargo: Says| {
        [
            (true, 0, n, labels),
            (false, 0, 0, need),
            (true, 900, 0, embargo),
        ]
    };
    let whole = || row(8, Says::Labels, line(NEED), line("Nuclear Embargo: 01:00"));
    let theirs = || row(8, Says::Nothing, line(NEED), line("Nuclear Embargo: 01:00"));
    let under = || row(0, Says::Labels, line(NEED), line("Nuclear Embargo: 01:00"));
    let captured = || {
        row(
            8,
            Says::Labels,
            Says::Nothing,
            line("Nuclear Embargo: 01:00"),
        )
    };
    let silent = |n| row(n, Says::Nothing, Says::Nothing, Says::Nothing);
    let rows: [Row; 9] = [
        ("own", owner, whole()),
        ("infiltrated", other, theirs()),
        ("another's", other, silent(0)),
        ("a pick", owner, under()),
        ("the rally pick", owner, under()),
        ("captured", owner, captured()),
        ("no city", owner, silent(8)),
        ("a site", owner, silent(0)),
        // Last, for no pact is undone here.
        (
            "an ally's",
            other,
            row(0, Says::Nothing, line(NEED), line("Nuclear Embargo: 01:00")),
        ),
    ];
    let (mut cells, mut wrong) = (0, Vec::new());
    let mut ask = |s: &mut Stage, what: &str, had: bool, frames: i64, n: usize, says: Says| {
        let sim = s.d.app.world.runner.sim_mut_for_a_test();
        sim.tech[0].tech[coinage] = had;
        sim.combat.nukes.stamp = vec![stamp(frames, sim.frame), 0];
        assert_eq!(i64::from(sim.nuke_embargo(0)), frames);
        let (world, input) = (&s.d.app.world, &s.d.app.input);
        let slots = frame::laid_slots(world, input);
        let shown = frame::market_window(world, input, &slots, SIZE);
        let ours = (sales_laid(s), shown.sales.len(), shown.says);
        cells += 1;
        if ours != (n, n, says.clone()) {
            wrong.push(format!(
                "{what}, Coinage {had}, {frames}: {ours:?}, theirs {n} {says:?}"
            ));
        }
    };
    for (what, seat, asked) in rows {
        let sim = s.d.app.world.runner.sim_mut_for_a_test();
        let b = &mut sim.buildings[body];
        b.infiltrated = 2 * u8::from(what == "infiltrated");
        b.city = (what != "no city").then_some(city);
        b.active = what != "a site";
        sim.cities.cities[city].race = if what == "captured" { Some(1) } else { race };
        if what == "an ally's" {
            sim.make_allies(0, 1);
        }
        s.d.app.input.player = seat;
        s.d.app.input.picking = match what {
            "a pick" => Some(input::OPTION_ATTACK_GROUND),
            "the rally pick" => Some(input::OPTION_GATHER),
            _ => None,
        };
        for (had, frames, n, says) in asked {
            ask(&mut s, what, had, frames, n, says);
        }
    }
    // The timer, and no Coinage under an embargo.
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
    sim.buildings[body].active = true;
    s.d.app.input.player = owner;
    for (had, frames, says) in [
        (true, 3_218, "Nuclear Embargo: 03:34"),
        (true, 14, "Nuclear Embargo: 00:00"),
        (false, 900, NEED),
    ] {
        ask(&mut s, "own", had, frames, 0, line(says));
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    println!("A_MARKET_SAYS: {} of {cells} part", wrong.len());
    assert!(wrong.is_empty(), "{} of {cells}: {wrong:#?}", wrong.len());
}

/// The left window as the frame draws it, with `market` beside its cells.
fn market_drawn(s: &Stage, market: &frame::market::Window) -> crate::selection::Texels {
    let (world, input) = (&s.d.app.world, &s.d.app.input);
    let f = frame::console_frame(world, 0).expect("the console's frame");
    f.left_shown(false, None, &frame::laid_slots(world, input), &[], market)
}

/// **The line stands centred in the options' window** (item 5755): its rows
/// and columns, against `Buffer::wrap_cent`'s rectangle in the runs, 0 to 313
/// by 70 to 161 where `wrap_height` is one line's 21.
#[test]
fn a_market_s_line_is_centred_in_its_window() {
    let Some(mut s) = medieval() else {
        return;
    };
    a_market(&mut s);
    let f = frame::console_frame(&s.d.app.world, 0).expect("the console's frame");
    let (l, t, r, b) = f.options;
    assert_eq!((r - l, b - t), (313, 161), "`IFaceOptions`' own");
    let bare = market_drawn(&s, &Default::default());
    let mut seen = Vec::new();
    for line in [&frame::market::embargo_line(900)[..], frame::market::NEED] {
        let says = frame::market::Says::Line(line.into());
        let shown = frame::market::Window {
            sales: Vec::new(),
            says,
        };
        let win = market_drawn(&s, &shown);
        let parts = |&i: &usize| win.rgba[4 * i..4 * i + 4] != bare.rgba[4 * i..4 * i + 4];
        let at = Vec::from_iter((0..win.w * win.h).filter(parts));
        let xs = at.iter().map(|i| (i % win.w) as i32 - l);
        let ys = at.iter().map(|i| (i / win.w) as i32 - t);
        let span = |v: Vec<i32>| (*v.iter().min().unwrap(), *v.iter().max().unwrap());
        seen.push((span(xs.collect()), span(ys.collect())));
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    println!("A_MARKET_S_LINES: {seen:?}");
    for (n, ((x0, x1), (y0, y1))) in (1..).zip(seen) {
        // Even about the middle, but for the shadow and a side bearing.
        assert!((x0 + x1 - 313).abs() <= 4, "columns {x0} to {x1}");
        let top = (161 - 21 * n) / 2;
        assert!(top <= y0 && y1 <= top + 21 * n, "rows {y0} to {y1}");
        assert!(y0 < top + 21 && y1 >= top + 21 * (n - 1), "{n} lines");
    }
}

/// **A sale the mouse holds is greyed, its price red** (item 5755):
/// `IFaceMarket::on_button_redraw@008131e0` asks `Button::state & 1`, 8 of 8
/// (`pass-1244/runner-6/sales.py`). The left press sets it, the pointer off
/// the button clears it and back on it sets it again
/// (`Button::on_mouse_move@00525610`), and its release ends it.
#[test]
fn a_sale_held_by_the_mouse_is_greyed() {
    let Some(mut s) = medieval() else {
        return;
    };
    a_market(&mut s);
    s.d.app.world.runner.sim_mut_for_a_test().tech[0].power = Some(4);
    let shown = |s: &Stage| {
        let (world, input) = (&s.d.app.world, &s.d.app.input);
        frame::market_window(world, input, &frame::laid_slots(world, input), SIZE)
    };
    let held = |s: &Stage| Vec::from_iter(shown(s).sales.iter().filter(|b| b.held).map(|b| b.grid));
    let cells = frame::laid_cells(&s.d.app.world, &s.d.app.input, SIZE);
    let sales = Vec::from_iter(cells.iter().filter(|c| frame::market::is_sale(&c.slot)));
    let lit = market_drawn(&s, &shown(&s));
    let (mut greyed, off) = (0, (900, 500));
    for c in &sales {
        let at = (c.rect.x + c.rect.w / 2, c.rect.y + c.rect.h / 2);
        s.d.move_to(at.0, at.1);
        assert_eq!(held(&s), []);
        s.d.press(MouseButton::Left);
        assert_eq!(held(&s), [c.slot.grid]);
        let win = shown(&s);
        // As the same sale greyed, and not as it was.
        let mut dark = win.clone();
        dark.sales
            .iter_mut()
            .for_each(|b| (b.disabled, b.held) = (b.held, false));
        let drawn = market_drawn(&s, &win).rgba;
        assert_eq!(drawn, market_drawn(&s, &dark).rgba);
        greyed += usize::from(drawn != lit.rgba);
        s.d.move_to(off.0, off.1);
        assert_eq!(held(&s), []);
        s.d.move_to(at.0, at.1);
        assert_eq!(held(&s), [c.slot.grid]);
        s.d.move_to(off.0, off.1);
        s.d.release(MouseButton::Left);
        s.d.move_to(at.0, at.1);
        assert_eq!(held(&s), []);
        // The right button holds none.
        s.d.press(MouseButton::Right);
        assert_eq!(held(&s), []);
        s.d.move_to(off.0, off.1);
        s.d.release(MouseButton::Right);
    }
    // Another's prices are its leader's, here the Nubians'.
    let body = s.d.app.input.selection[0].o;
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
    let body = sim.building_by_o(0, body).expect("the Market");
    sim.buildings[body].infiltrated = 2;
    let prices = [0, 1].map(|who| sim.calc_market_prices(who, 0).1);
    assert_ne!(prices[0], prices[1]);
    s.d.app.input.player = 1;
    assert_eq!(shown(&s).sales[0].price, prices[0]);
    let _ = std::fs::remove_dir_all(&s.saves);
    assert_eq!((sales.len(), greyed), (8, 8));
}

/// **An enemy's Market that holds one's own unit lays four buttons** (item
/// 5731, `docs/CLIENT_INPUT.md` §158.4): neither marked nor decided it
/// stands in the ordinary window, its two trains, the way out and the rally
/// point; marked or decided in the Market's, with the eight sales. Run on
/// run1164's Market 2018 with a Citizen of slot 0's inside
/// (`pass-1243/reader-e/e1.py`).
#[test]
fn an_enemy_s_market_that_holds_ours_lays_four() {
    use frame::slots::DARK;
    let Some(mut s) = medieval() else {
        return;
    };
    let body = a_market(&mut s);
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
    // The Nubians', whose sales ours laid before this item too.
    sim.tech[0].power = Some(4);
    let at = sim.buildings[body].pos;
    let citizen = sim.init_unit(1, (CITIZEN - UNIT0) as usize, at);
    sim.buildings[body].garrison = vec![citizen];
    s.d.app.input.player = 1;
    let four = [
        (input::OPTION_TRAIN, 0x3b, (0, 0)),
        (input::OPTION_TRAIN, 0x3d, (1, 0)),
        (input::OPTION_EJECT_ALL, -1, (3, 0)),
        (input::OPTION_GATHER, -1, (4, 0)),
    ];
    let mut laid = Vec::new();
    for (mark, decided) in [(0, false), (2, false), (0, true)] {
        let sim = s.d.app.world.runner.sim_mut_for_a_test();
        sim.buildings[body].infiltrated = mark;
        sim.leaders.victory_checked = decided;
        let cells = cells_laid(&s);
        assert!(cells.iter().all(|c| c.disable & DARK != 0), "{cells:?}");
        let cell = |c: &Slot| (c.option, c.ty, c.grid);
        assert_eq!(Vec::from_iter(cells.iter().take(4).map(cell)), four);
        laid.push((cells.len(), sales_laid(&s)));
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    assert_eq!(laid, [(4, 0), (12, 8), (12, 8)]);
}

/// What [`the_library_s_window_asks_the_first_library`] expects of a bar:
/// the Library's window, and else the ordinary one.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Shelf {
    /// The Library's, its 32 buttons.
    Window,
    /// The Library's with no button (`options_disabled`).
    Shut,
    /// The ordinary window, empty.
    Bare,
    /// Its researches, and with `true` the way out and the rally point.
    Ordinary(bool),
    /// The way out and the rally point alone.
    Ways,
    /// The way out alone.
    Out,
}

/// **The Library's window asks the leader's first Library, and never the
/// selected ones** (item 5731, `docs/CLIENT_INPUT.md` §158.4):
/// `IFaceMain::update_visibility@00809980` puts the alliance, the bit and the
/// decided question to `LeaderData::get_first_library@006db6c0`, the first
/// that stands finished in an assimilated city; with none the ordinary
/// window stays. The first five rows are the pass's (`pass-1243/reader-e/e2.py`),
/// the others item 5731's own (`item-5731/lib1.py`), all on run1164's packet.
#[test]
fn the_library_s_window_asks_the_first_library() {
    use Shelf::{Bare, Ordinary, Out, Shut, Ways, Window};
    use frame::slots::DARK;
    let Some(mut s) = medieval() else {
        return;
    };
    let home = std::path::PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    let file = home.join("ron-data/train-grid/run1164-library.tsv");
    let Ok(text) = std::fs::read_to_string(file) else {
        println!("skipping: no ~/ron-data/train-grid/run1164-library.tsv");
        let _ = std::fs::remove_dir_all(&s.saves);
        return;
    };
    let bodies = s.plant_group(LIBRARY, 2);
    s.no_library_but(&bodies);
    // The Medieval leader whose finished Library holds a Citizen.
    let mut lines = text.lines().map(|l| Vec::from_iter(l.split('\t')));
    let row = lines.find(|f| f[0].starts_with("2 ") && f[0].ends_with(" 1b3:1:1"));
    let row = row.expect("the Medieval row");
    s.pose_case(&Vec::from_iter(row[0].split(' ')));
    let mut ordinary = frame::slots::place(&told_bar(row[1]), (5, 4));
    ordinary.sort_by_key(|c| (c.grid.1, c.grid.0));
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
    sim.tech[0].epochs = 16;
    let stand = [0, 1].map(|b| sim.buildings[bodies[b]].index);
    assert!(stand[0] < stand[1]);
    let own = sim.buildings[s.capital].city;
    let mut cities = sim.cities.cities.iter();
    let captured = cities.position(|c| c.alive && c.race != Some(0));
    assert!(own.is_some() && captured.is_some());
    let at = sim.buildings[s.capital].pos;
    let citizen = sim.init_unit(1, (CITIZEN - UNIT0) as usize, at);
    let (first, second, both): (&[usize], &[usize], &[usize]) = (&[0], &[1], &[0, 1]);
    const CITY: u8 = 0;
    const TAKEN: u8 = 1;
    const NONE: u8 = 2;
    // Selected; each one's city, or 3 for no Library there; each one's bit;
    // the one that holds the seat's; allied; decided; the seat; what lays.
    type Row = (
        &'static [usize],
        [u8; 2],
        [bool; 2],
        Option<usize>,
        bool,
        bool,
        u8,
        Shelf,
    );
    let (no, yes) = (false, true);
    let rows: [Row; 32] = [
        (both, [CITY; 2], [no; 2], None, yes, no, 1, Window),
        (both, [CITY; 2], [yes; 2], None, no, no, 1, Window),
        (second, [CITY; 2], [no, yes], None, no, no, 1, Ordinary(no)),
        (second, [CITY; 2], [yes, no], None, no, no, 1, Window),
        (both, [CITY; 2], [no; 2], None, yes, yes, 1, Window),
        // One's own.
        (first, [TAKEN, 3], [no; 2], None, no, no, 0, Bare),
        (first, [TAKEN, 3], [no; 2], Some(0), no, no, 0, Ways),
        (second, [CITY, TAKEN], [no; 2], None, no, no, 0, Shut),
        (first, [NONE, 3], [no; 2], None, no, no, 0, Bare),
        (both, [CITY, TAKEN], [no; 2], None, no, no, 0, Window),
        // An ally's.
        (first, [TAKEN, 3], [no; 2], None, yes, no, 1, Bare),
        (first, [TAKEN, 3], [no; 2], Some(0), yes, no, 1, Out),
        (second, [CITY, TAKEN], [no; 2], None, yes, no, 1, Shut),
        (first, [NONE, 3], [no; 2], None, yes, no, 1, Bare),
        (both, [TAKEN; 2], [no; 2], None, yes, no, 1, Bare),
        (both, [CITY, TAKEN], [no; 2], None, yes, no, 1, Window),
        (first, [TAKEN, 3], [no; 2], None, yes, yes, 1, Bare),
        (first, [TAKEN, 3], [no; 2], Some(0), yes, yes, 1, Out),
        (second, [CITY, TAKEN], [no; 2], None, yes, yes, 1, Shut),
        (both, [TAKEN; 2], [no; 2], None, yes, yes, 1, Bare),
        (both, [CITY, TAKEN], [no; 2], None, yes, yes, 1, Window),
        // No ally's.
        (first, [TAKEN, 3], [yes, no], None, no, no, 1, Bare),
        (second, [CITY, TAKEN], [no, yes], None, no, no, 1, Bare),
        (second, [CITY, TAKEN], [yes, no], None, no, no, 1, Shut),
        (both, [TAKEN; 2], [yes; 2], None, no, no, 1, Bare),
        (first, [TAKEN, 3], [yes, no], None, no, yes, 1, Bare),
        (second, [CITY, TAKEN], [no, yes], None, no, yes, 1, Shut),
        (both, [CITY; 2], [yes, no], None, no, no, 1, Window),
        (both, [CITY; 2], [no, yes], None, no, no, 1, Bare),
        (both, [CITY; 2], [no; 2], Some(1), no, no, 1, Bare),
        (
            second,
            [CITY; 2],
            [no; 2],
            Some(1),
            no,
            no,
            1,
            Ordinary(yes),
        ),
        (second, [CITY; 2], [yes, no], Some(1), no, no, 1, Window),
    ];
    let (mut alike, mut wrong) = ([0, 0], Vec::new());
    for (k, row) in rows.iter().enumerate() {
        let &(sel, cities, marks, holds, allied, decided, seat, want) = row;
        let sim = s.d.app.world.runner.sim_mut_for_a_test();
        for (i, &b) in bodies.iter().enumerate() {
            let b = &mut sim.buildings[b];
            let ty = if cities[i] == 3 { BARRACKS } else { LIBRARY };
            (b.ty, b.is_library) = (Some((ty - BUILD0) as usize), ty == LIBRARY);
            b.city = [own, captured, None, own][usize::from(cities[i])];
            b.infiltrated = u8::from(marks[i]) << 1;
            b.garrison = Vec::from_iter((holds == Some(i)).then_some(citizen));
        }
        (sim.leaders.allied[1][0], sim.leaders.allied[0][1]) = (allied, allied);
        sim.leaders.victory_checked = decided;
        let world = &s.d.app.world;
        let window = frame::library::window(world.runner.sim(), &world.names.roster, 0);
        assert!(window.len() > 30, "the window's: {}", window.len());
        let input = &mut s.d.app.input;
        (input.player, input.building) = (seat, true);
        input.selection = Vec::from_iter(sel.iter().map(|&i| ObjId {
            who: 0,
            o: stand[i],
        }));
        let way = [input::OPTION_EJECT_ALL, input::OPTION_GATHER];
        let mut expected = match want {
            Window => window,
            Shut | Bare => vec![],
            Ordinary(_) => ordinary.clone(),
            Ways => vec![
                Slot::typeless(way[0], (2, 3)),
                Slot::typeless(way[1], (3, 3)),
            ],
            Out => vec![Slot::typeless(way[0], (2, 3))],
        };
        if want == Ordinary(false) {
            expected.retain(|c| !way.contains(&c.option));
        }
        for c in &mut expected {
            c.disable |= if seat == 0 || want == Out { 0 } else { DARK };
        }
        let mut ours = cells_laid(&s);
        expected.sort_by_key(|c| (c.grid.1, c.grid.0));
        if want != Window {
            ours = greyed(ours);
        }
        let shown = frame::panels(&s.d.app.world, &s.d.app.input);
        let up = [Window, Shut].contains(&want);
        if ours == expected && (shown.library, shown.options) == (up, !up) {
            alike[usize::from(k >= 5)] += 1;
        } else {
            let (l, o) = (shown.library, shown.options);
            wrong.push(format!(
                "{k} {row:?}: window {l}, options {o}, ours {ours:?}, theirs {expected:?}"
            ));
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    println!("FIRST_LIBRARY {alike:?} of [5, {}]", rows.len() - 5);
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
}
