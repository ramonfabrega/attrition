//! Item 5668 (`docs/CLIENT_INPUT.md` §155): a Citizen's right press on a
//! forest, a mountain or oil, each cell held to the package the original's
//! own handler writes on run1164's packet (`gather_press.py`'s `cases_a.py`,
//! 47 cells, `reach.py`, 14, and `corner.py`, 5), its objects named as the stage's. A row
//! keeps the run's own coordinates: the stage moves the pointer and the
//! buildings together by whole cells, since the search counts cells.
use super::map_pick::drawn;
use super::six::bytes;
use super::*;
use sim::world::{Cell, Owner, Pos, UNITS_PER_CELL};
use winit::keyboard::ModifiersState as M;

const CAMP: i32 = 0x1a2;
const MINE: i32 = 0x1a3;
const WELL: i32 = 0x1a5;
const PLATFORM: i32 = 0x1a6;
const SCHOLAR: i32 = 0x34;
const CARAVAN: i32 = 0x3b;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Ground {
    Bare,
    Tree,
    Mountain,
    Oil,
}
use Ground::{Bare, Mountain, Oil, Tree};

/// A building of the run: its number, owner (0 the presser's), type,
/// position, and how many gather there of how many.
#[derive(Clone, Copy, Debug)]
struct Site {
    o: i32,
    who: u8,
    ty: i32,
    at: (i32, i32),
    held: (usize, i32),
    /// How many of those `held` are off the map (`room.py`'s poke).
    away: usize,
    finished: bool,
}

const fn site(o: i32, ty: i32, at: (i32, i32), held: (usize, i32)) -> Site {
    Site {
        o,
        who: 0,
        ty,
        at,
        held,
        away: 0,
        finished: true,
    }
}

/// What the press sends.
#[derive(Clone, Copy, Debug)]
enum Sent {
    Nothing,
    /// `gather` at the run's building, with the queue.
    Gather(i32, u8),
    /// The ground's `move_to`.
    Move,
    /// Ctrl's, `ATTACK_TO`.
    Attack,
}
use Sent::{Attack, Gather, Move, Nothing};

/// The press beside the plain one: one Citizen, no key, at war, the ground
/// lit and nobody's, Oil available.
#[derive(Clone, Copy, Debug)]
struct How {
    members: &'static [i32],
    keys: M,
    allied: bool,
    /// `seen2` holds the seat's bit; the cell is the seat's own.
    lit: bool,
    owned: bool,
    oil: bool,
    /// The presser is one of those who gather there.
    among: bool,
}
const PLAIN: How = How {
    members: &[CITIZEN],
    keys: M::empty(),
    allied: false,
    lit: true,
    owned: false,
    oil: true,
    among: false,
};

struct Cell47 {
    name: &'static str,
    ground: Ground,
    at: (i32, i32),
    sites: Vec<Site>,
    how: How,
    sent: Sent,
}

/// The run's cells, by the names its prints give them.
fn table() -> Vec<Cell47> {
    let (t1, t8) = ((36960, 15840), (42720, 16992));
    // The well's corner tile (`corner.py`): the run's own pointer is 15 px off
    // its anchor, inside ours' pick (24 px) and not the original's.
    let (rock, well_at) = ((38688, 13728), (36960, 18528));
    let camp = |held| site(2001, CAMP, (38208, 15744), held);
    let far_camp = |held| site(2008, CAMP, (44160, 17280), held);
    let mine = |held| site(2015, MINE, (39552, 14400), held);
    let well = |held| site(2007, WELL, (37248, 18816), held);
    let raw = |s: Site| Site {
        finished: false,
        ..s
    };
    let theirs = |s: Site| Site { who: 1, ..s };
    let keys = |keys| How { keys, ..PLAIN };
    let by = |members| How { members, ..PLAIN };
    let shift_alt = M::SHIFT | M::ALT;
    let mut t = Vec::new();
    let mut row = |name, ground, at, sites: &[Site], how, sent| {
        t.push(Cell47 {
            name,
            ground,
            at,
            sites: sites.to_vec(),
            how,
            sent,
        });
    };
    let open = camp((0, 5));
    row("A1", Tree, t1, &[open], PLAIN, Gather(2001, 2));
    row(
        "A1m",
        Mountain,
        rock,
        &[mine((3, 6))],
        PLAIN,
        Gather(2015, 2),
    );
    row("A1o", Oil, well_at, &[well((0, 1))], PLAIN, Gather(2007, 2));
    let full = [far_camp((3, 3)), open];
    row("A2", Tree, t8, &full, PLAIN, Nothing);
    row("A2p", Tree, t1, &[camp((0, 0))], PLAIN, Nothing);
    row("A2pc", Tree, t1, &[camp((0, 1))], PLAIN, Gather(2001, 2));
    row("A2m", Mountain, rock, &[mine((3, 3))], PLAIN, Nothing);
    row(
        "A2mc",
        Mountain,
        rock,
        &[mine((3, 4))],
        PLAIN,
        Gather(2015, 2),
    );
    row("A2o", Oil, well_at, &[well((0, 0))], PLAIN, Nothing);
    row(
        "A2oc",
        Oil,
        well_at,
        &[well((0, 2))],
        PLAIN,
        Gather(2007, 2),
    );
    // `A4ut` and `A4um` are seen by the run's own `was_seen`.
    row("A3t", Tree, (35424, 6624), &[], PLAIN, Move);
    row("A4ut", Tree, (43104, 864), &[], PLAIN, Move);
    row("A3m", Mountain, (37536, 10656), &[], PLAIN, Move);
    row("A4um", Mountain, (20640, 14112), &[], PLAIN, Move);
    row("A3o", Oil, (11616, 25440), &[], PLAIN, Move);
    let dark = How {
        lit: false,
        ..PLAIN
    };
    row("A4uo", Oil, (864, 12384), &[], dark, Move);
    row("A3x", Tree, t1, &[raw(open)], PLAIN, Move);
    row("A3xm", Mountain, rock, &[raw(mine((3, 6)))], PLAIN, Move);
    row("A3xo", Oil, well_at, &[raw(well((0, 1)))], PLAIN, Move);
    row("G", Bare, (37728, 15456), &[open], PLAIN, Move);
    row("S", Tree, t1, &[open], keys(M::SHIFT), Gather(2001, 1));
    row("Sf", Tree, t8, &full, keys(M::SHIFT), Nothing);
    row("Sc", Tree, t1, &[open], keys(M::CONTROL), Attack);
    let two = by(&[CITIZEN, CITIZEN]);
    row("W", Tree, t1, &[open], two, Gather(2001, 2));
    row("W1", Tree, t1, &[camp((0, 1))], two, Gather(2001, 2));
    row(
        "X",
        Tree,
        t1,
        &[open],
        by(&[CITIZEN, SOLDIER]),
        Gather(2001, 2),
    );
    row(
        "X2",
        Tree,
        t1,
        &[open],
        by(&[SOLDIER, CITIZEN]),
        Gather(2001, 2),
    );
    row("X3", Tree, t1, &[open], by(&[SOLDIER]), Move);
    row("U", Tree, t1, &[open], dark, Move);
    row("U1", Tree, t1, &[open], PLAIN, Gather(2001, 2));
    let owned = How {
        owned: true,
        ..dark
    };
    row("U2", Tree, t1, &[open], owned, Gather(2001, 2));
    row("D0", Tree, t1, &[theirs(open)], dark, Move);
    let allied = How {
        allied: true,
        ..PLAIN
    };
    row("D1", Tree, t1, &[theirs(open)], allied, Move);
    let moved = |held| site(2001, CAMP, (t1.0 + 1400, t1.1), held);
    let nearer = Site {
        o: 9001,
        ..theirs(open)
    };
    row(
        "D2",
        Tree,
        t1,
        &[moved((4, 5)), nearer],
        allied,
        Gather(2001, 2),
    );
    row("D3", Tree, t1, &[moved((4, 4)), nearer], allied, Nothing);
    let between = (38688, 14304);
    let retyped = |held| Site {
        ty: CAMP,
        ..mine(held)
    };
    row(
        "N",
        Tree,
        between,
        &[open, mine((3, 6))],
        PLAIN,
        Gather(2001, 2),
    );
    row(
        "N1",
        Tree,
        between,
        &[open, retyped((3, 6))],
        PLAIN,
        Gather(2015, 2),
    );
    row(
        "N2",
        Tree,
        between,
        &[open, retyped((3, 3))],
        PLAIN,
        Nothing,
    );
    row("R", Mountain, (38112, 12768), &[mine((3, 6))], PLAIN, Move);
    let among = How {
        among: true,
        ..PLAIN
    };
    row("Q", Tree, t8, &full, PLAIN, Nothing);
    row("Q1", Tree, t8, &full, among, Nothing);
    row("K", Tree, t1, &[open], keys(shift_alt), Gather(2001, 0));
    row("K1", Tree, t1, &[open], keys(M::ALT), Gather(2001, 2));
    row("Y Scholar", Tree, t1, &[open], by(&[SCHOLAR]), Move);
    row("Y Caravan", Tree, t1, &[open], by(&[CARAVAN]), Move);
    row("Y 0x36", Tree, t1, &[open], by(&[GENERAL]), Move);
    let no_oil = How {
        oil: false,
        ..PLAIN
    };
    row("O1", Oil, well_at, &[well((0, 1))], no_oil, Move);
    // `reach.py`: every one past 0x600 world units of the building.
    let tile = |x: i32, y: i32| (x * 192 + 96, y * 192 + 96);
    for (x, y, sent) in [
        (200, 72, Gather(2001, 2)),
        (224, 84, Nothing),
        (192, 86, Gather(2001, 2)),
        (220, 88, Nothing),
        (196, 90, Gather(2001, 2)),
    ] {
        let sites = [open, far_camp((3, 3))];
        row("reach, tree", Tree, tile(x, y), &sites, PLAIN, sent);
    }
    for (x, y, found) in [
        (196, 64, false),
        (200, 64, true),
        (204, 64, true),
        (208, 64, true),
        (212, 67, false),
        (196, 68, true),
        (200, 68, true),
        (210, 68, true),
        (212, 68, true),
    ] {
        let sent = if found { Gather(2015, 2) } else { Move };
        let sites = [mine((3, 6))];
        row("reach, mountain", Mountain, tile(x, y), &sites, PLAIN, sent);
    }
    // Item 5677 (§159). `room.py`: three of three on the chain, one or all
    // of them off the map.
    for away in [1, 3] {
        let short = Site {
            away,
            ..far_camp((3, 3))
        };
        row("room", Tree, t8, &[short, open], PLAIN, Gather(2008, 2));
    }
    // `platform.py` on run883b: Platform 1/2021 with its one Citizen inside,
    // and 1/2024 with nobody, on the tile by the anchor and on the corner's.
    let full = site(2021, PLATFORM, (34176, 30336), (1, 1));
    let empty = site(2024, PLATFORM, (28032, 31104), (0, 1));
    for (name, d) in [("platform", 96), ("platform's corner", 288)] {
        let at = |s: Site| (s.at.0 - d, s.at.1 - d);
        row(name, Oil, at(full), &[full], PLAIN, Nothing);
        row(name, Oil, at(empty), &[empty], PLAIN, Gather(2024, 2));
    }
    t
}

/// The run's package: its `group` the selection, its building the stage's,
/// its point where the pointer stands.
fn wanted(sent: Sent, members: &[i16], named: &[(i32, i16)], at: Pos) -> Vec<Vec<Command>> {
    let hex = match sent {
        Nothing => return vec![],
        Gather(o, queue) => format!(
            "000101010013{:02x}{:02x}0000{queue:02x}000000",
            o & 0xff,
            o >> 8
        ),
        Move => "00010101000760900000e03d000000000000000000000102003200".into(),
        Attack => "00010101000760900000e03d000000000000000000000202ffff00".into(),
    };
    let mut cmds = rondata::commands::decode(&bytes(&hex)).expect("a run's");
    for c in &mut cmds {
        match c {
            Command::Group { who, objects } => (*who, *objects) = (0, members.to_vec()),
            Command::Gather { ox, .. } => {
                *ox = named.iter().find(|n| n.0 == *ox).expect("a site").1.into();
            }
            Command::MoveTo { to_x, to_y, .. } => (*to_x, *to_y) = (at.x, at.y),
            c => panic!("{c:?} is not in the run"),
        }
    }
    vec![cmds]
}

/// A ground point is where the click met the ground, within a pixel's
/// ground of the tile's centre; every other field is the run's, but the
/// plain move's formation, which the run poked (`drag_form` 0).
fn same(got: &[Vec<Command>], want: &[Vec<Command>], at: Pos) -> bool {
    let bytes = |all: &[Vec<Command>]| -> Vec<Vec<u8>> {
        all.iter()
            .map(|package| {
                let mut p = package.clone();
                for c in &mut p {
                    let Command::MoveTo {
                        to_x, to_y, form, ..
                    } = c
                    else {
                        continue;
                    };
                    if (*to_x - at.x).abs() <= 48 && (*to_y - at.y).abs() <= 48 {
                        (*to_x, *to_y) = (at.x, at.y);
                    }
                    *form = (*form).min(0);
                }
                rondata::commands::encode(&p)
            })
            .collect()
    };
    bytes(got) == bytes(want)
}

/// The run's point moved by whole cells so its cell is `home`.
fn moved((x, y): (i32, i32), from: Cell, home: Cell) -> Pos {
    Pos::new(
        x + (home.x - from.x) * UNITS_PER_CELL,
        y + (home.y - from.y) * UNITS_PER_CELL,
    )
}

/// A cell of the opening screen with no camp of slot 0's in reach, where
/// every row's pointer draws on bare ground.
fn home(s: &Stage, rows: &[Cell47]) -> Cell {
    let a = &s.d.app;
    let sim = a.world.runner.sim();
    let (scene, terrain) = (a.world.runner.scene(None), a.world.runner.terrain());
    let view = input::View {
        matrix: a.camera.to_screen_matrix(),
        screen: pinned_screen(),
        size: a.size(),
        scene: &scene,
        terrain: &terrain,
        sim: Some(sim),
        cells: &[],
        bar: false,
    };
    let near = sim.buildings[s.capital].pos.cell();
    let clear = |c: Cell| {
        rows.iter().all(|r| {
            let p = moved(r.at, Pos::new(r.at.0, r.at.1).cell(), c);
            let (x, y) = view.pixel(p.x, p.y, view.ground_z(p.x, p.y));
            (150..1700).contains(&x)
                && (150..700).contains(&y)
                && view
                    .target(input::Eyes { who: 0, all: true }, x, y)
                    .is_none()
                && input::ground_at(&view, x, y)
                    .is_some_and(|g| (g.x - p.x).abs() <= 48 && (g.y - p.y).abs() <= 48)
        })
    };
    (-8..=8)
        .flat_map(|y| (-8..=8).map(move |x| Cell::new(near.x + x, near.y + y)))
        .find(|&c| clear(c))
        .expect("a bare cell on the opening screen")
}

/// Every row pressed on one stage: `each` hears the row, the window after
/// its press, the packages sent, the run's and the ground pressed.
fn walk(
    rows: &[Cell47],
    mut each: impl FnMut(&Cell47, &mut App, Vec<Vec<Command>>, Vec<Vec<Command>>, Pos),
) -> bool {
    let Some(mut s) = stage(false) else {
        return false;
    };
    let base = Needs {
        sel: Sel::Unit(CITIZEN),
        page: None,
        learned: false,
        armed: false,
        upgrade: None,
    };
    s.set(&base, false);
    s.d.app.camera = s.camera;
    let home = home(&s, rows);
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
    let spare = sim.buildings[s.capital].pos;
    let mut unit = |ty: i32| {
        let u = sim.init_unit(0, (ty - UNIT0) as usize, spare);
        (ty, u, sim.units[u].index)
    };
    let units = [CITIZEN, CITIZEN, SOLDIER, SCHOLAR, CARAVAN, GENERAL].map(&mut unit);
    let hands: Vec<usize> = (0..6).map(|_| unit(CITIZEN).1).collect();
    // The start's own camps stand out of every search.
    for b in &mut sim.buildings {
        let ty = b.ty.map(|t| t as i32 + BUILD0);
        if b.owner == 0 && matches!(ty, Some(CAMP | MINE | WELL)) {
            b.active = false;
        }
    }
    let mut stood: BTreeMap<(u8, i32, i32), usize> = BTreeMap::new();
    for r in rows {
        let from = Pos::new(r.at.0, r.at.1).cell();
        let at = moved(r.at, from, home);
        let sim = s.d.app.world.runner.sim_mut_for_a_test();
        for &b in stood.values() {
            sim.buildings[b].alive = false;
        }
        let taken: Vec<_> = {
            let mut left: Vec<_> = units.iter().collect();
            let mut take = |ty| {
                let i = left.iter().position(|u| u.0 == ty).expect("a unit");
                left.remove(i)
            };
            r.how.members.iter().map(|&ty| take(ty)).collect()
        };
        let mut named = Vec::new();
        for site in &r.sites {
            let p = moved(site.at, from, home);
            let b = *stood
                .entry((site.who, p.x, p.y))
                .or_insert_with(|| sim.add_building(site.who, p, 0));
            let mut chain = hands[..site.held.0].to_vec();
            if r.how.among && site.held.0 > 0 {
                chain[0] = taken[0].1;
            }
            let bd = &mut sim.buildings[b];
            (bd.alive, bd.active) = (true, site.finished);
            bd.ty = Some((site.ty - BUILD0) as usize);
            // Each at work there by its own order; the links are the row's.
            let platform = site.ty == PLATFORM;
            for &u in &chain {
                sim.add_gather_order(u, b, sim::orders::QueuePos::New, false);
            }
            for (i, &u) in chain.iter().enumerate() {
                let next = chain.get(i + 1).copied().filter(|_| !platform);
                sim.units[u].gather_down = next;
                sim.units[u].on_map = !platform && i >= site.away;
            }
            let bd = &mut sim.buildings[b];
            bd.garrison.clear();
            if platform {
                bd.garrison = std::mem::take(&mut chain);
            }
            bd.gather_head = chain.first().copied();
            bd.gather_max = Some(site.held.1);
            bd.visible |= 1;
            named.push((site.o, bd.index));
        }
        let (tile, cell) = (at.tile(), at.cell());
        let held = (sim.world.tile_mask(tile), sim.world.cell_data(cell));
        let mask = match r.ground {
            Tree => 0x30,
            Mountain => 0x2,
            Oil if !r.sites.is_empty() => 0x3,
            _ => 0,
        };
        sim.world.set_tile_mask(tile, mask);
        let mut data = held.1;
        data.flags &= !sim::world::cell::OIL;
        if r.ground == Oil {
            data.flags |= sim::world::cell::OIL;
        }
        sim.world.set_cell_data(cell, data);
        let fog = (sim.world.width() * sim.world.height() * 4) as usize;
        assert!(sim.world.set_fog(vec![u8::from(r.how.lit) * 0xff; fog]));
        let owner = if r.how.owned {
            Owner::Player(0)
        } else {
            Owner::None
        };
        sim.world.set_owner(cell, owner, Owner::None);
        sim.economy.holdings[0].available[sim::world::OIL_GOOD] = r.how.oil;
        for (a, b) in [(0, 1), (1, 0)] {
            sim.leaders.at_war[a][b] = !r.how.allied;
            sim.leaders.allied[a][b] = r.how.allied;
        }
        let members: Vec<i16> = taken.iter().map(|u| u.2).collect();
        let a = &mut s.d.app;
        a.input.selection = members.iter().map(|&o| ObjId { who: 0, o }).collect();
        a.input.building = false;
        a.input.sent = Default::default();
        let (x, y) = drawn(a, at);
        a.deliver(Delivered::Modifiers(r.how.keys));
        let n = a.minted.len();
        s.d.click(MouseButton::Right, x, y);
        s.d.app.deliver(Delivered::Modifiers(M::empty()));
        let got: Vec<_> = s.d.app.minted[n..].iter().map(|o| o.2.clone()).collect();
        let want = wanted(r.sent, &members, &named, at);
        each(r, &mut s.d.app, got, want, at);
        let sim = s.d.app.world.runner.sim_mut_for_a_test();
        sim.world.set_tile_mask(tile, held.0);
        sim.world.set_cell_data(cell, held.1);
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    true
}

/// **The ledger's A-20**: a right press by a selection that gathers, on a
/// tree, a mountain or oil, asks for the nearest camp of the seat's own.
#[test]
fn a_citizen_s_press_on_a_tree_gathers() {
    let (rows, mut wrong) = (table(), Vec::new());
    walk(&rows, |r, _, got, want, at| {
        if !same(&got, &want, at) {
            wrong.push(format!("{} at {:?}: {got:?}, not {want:?}", r.name, r.at));
        }
    });
    assert!(
        wrong.is_empty(),
        "{} of {}:\n{}",
        wrong.len(),
        rows.len(),
        wrong.join("\n")
    );
}

/// The line the run's own `add_feedback` was handed on each cell it
/// printed (`a1.txt`, `a2.txt`, `b1.log`), by its slot of
/// `translated_strings.xml` and the building it names; every other cell of
/// `cases_a.py` said nothing.
fn said(name: &str) -> Option<(usize, Option<i32>)> {
    Some(match name {
        "A2" | "A2p" | "Sf" | "Q" | "Q1" | "D3" | "N2" => (692, Some(CAMP)),
        "A2m" => (692, Some(MINE)),
        "A2o" => (692, Some(WELL)),
        "A1" | "A2pc" | "S" | "W" | "W1" | "X" | "X2" | "U1" | "U2" | "D2" | "N" | "N1" | "K"
        | "K1" => (695, None),
        "A1m" | "A2mc" => (696, None),
        "A3t" | "A4ut" | "A3x" | "D1" => (697, None),
        "A3m" | "A4um" | "A3xm" | "R" => (699, None),
        "A3o" | "A3xo" => (698, None),
        _ => return None,
    })
}

/// **The camps' eight lines** (item 5685, §155.4): each cell of the run
/// says the sentence the run's setter was handed, read from the install by
/// its key, with `S_INVALID_ORDER` once; a cell that said nothing says
/// nothing here, and plays nothing.
#[test]
fn a_full_camp_s_press_says_so_and_plays_the_invalid_sound() {
    use crate::frame::feedback::{DURATION, INVALID_ORDER};
    let all = rondata::help::translated_strings(&crate::driven::install_path()).unwrap_or_default();
    let rows: Vec<Cell47> = table()
        .into_iter()
        .filter(|r| {
            !["reach", "room", "platform"]
                .iter()
                .any(|n| r.name.starts_with(n))
        })
        .collect();
    let (mut wrong, mut told) = (Vec::new(), std::collections::BTreeSet::new());
    let ran = walk(&rows, |r, a, _, _, _| {
        let want = said(r.name).map(|(slot, ty)| {
            let name = |t: i32| a.world.names.builds[(t - BUILD0) as usize].clone();
            told.insert((slot, ty));
            all[slot].replace("$BUILDINGNAME0", &ty.map(name).unwrap_or_default())
        });
        let sounds = std::mem::take(&mut a.refusals);
        let line = &a.input.feedback;
        let whole = line.duration == if want.is_some() { DURATION } else { 0 };
        let heard = vec![INVALID_ORDER; usize::from(want.is_some())];
        if line.text != want.clone().unwrap_or_default() || !whole || sounds != heard {
            wrong.push(format!(
                "{}: {:?} {sounds:?}, not {want:?}",
                r.name, line.text
            ));
        }
    });
    if !ran {
        return;
    }
    assert_eq!(told.len(), 8, "the camps' eight texts: {told:?}");
    assert!(
        wrong.is_empty(),
        "{} of {}:\n{}",
        wrong.len(),
        rows.len(),
        wrong.join("\n")
    );
}
