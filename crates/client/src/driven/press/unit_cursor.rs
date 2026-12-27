//! Item 5675 (`docs/CLIENT_INPUT.md` §157): the pointer's cursor over
//! another slot's object with units selected, each held to the number the
//! original's own handler gives `Cursors::set` in its preview,
//! `execute_at_cursor(1, 0)`, on run1164's packet (`tools/recomp/right_press.py
//! --cursor --who 1`, `~/ron-data/right-press/run1164-seat1-cursor-units-
//! {war,peace,ally,pairs}.tsv`).
use super::map_pick::{drawn, mapped};
use super::*;

/// `AABATTERY`, the run's `t11a`: it attacks, and nothing on the ground is
/// its target.
const ANTI_AIR: i32 = 0x11a;

/// What the rows select, by the run's cases.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Pick {
    /// A captain of the line (`far`, `trade`, `f6`, `tank`).
    Captain,
    /// A figure that is no captain (`near`).
    Figure,
    Citizen,
    AntiAir,
    /// A plane inside an Airbase (`plane`).
    Aboard,
}
use Pick::{Aboard, AntiAir, Captain, Citizen, Figure};

/// What the seat sees of the target.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Sight {
    Seen,
    /// Hidden by the fog, under the display reveal.
    Reveal,
    /// Hidden by the fog, so the search finds nothing.
    Fog,
}
use Sight::{Fog, Reveal, Seen};

const WAR: i32 = 0;
const PEACE: i32 = 1;
const ALLIED: i32 = 2;

/// `(the selection, the diplo both ways, the sight, the original's number)`:
/// 14 `0xe`, 27 `0x1b`, 10 `0xa`, 30 `0x1e`.
type Row = (&'static [Pick], i32, Sight, i32);

fn table() -> Vec<Row> {
    let mut t: Vec<Row> = Vec::new();
    // At war seen, at war named by the reveal alone, at peace, an ally's.
    for (sel, seen, reveal, peace, ally) in [
        (&[Captain][..], 14, 27, 27, -1),
        (&[Captain, Figure], 14, 27, 27, -1),
        (&[Figure], -1, -1, -1, -1),
        (&[AntiAir], 27, 27, 27, -1),
        (&[Aboard], 10, 10, 27, 30),
    ] {
        t.push((sel, WAR, Seen, seen));
        t.push((sel, WAR, Reveal, reveal));
        t.push((sel, WAR, Fog, -1));
        t.push((sel, PEACE, Seen, peace));
        t.push((sel, PEACE, Reveal, peace));
        t.push((sel, ALLIED, Seen, ally));
    }
    // The run's Citizen faults on the ground, and an ally's are its own arms.
    for sel in [&[Citizen][..], &[Citizen, Captain]] {
        t.push((sel, WAR, Seen, 14));
        t.push((sel, WAR, Reveal, 27));
        t.push((sel, PEACE, Seen, 27));
        t.push((sel, PEACE, Reveal, 27));
    }
    // A captain alone is asked (`run1164-seat1-cursor-units-pairs.tsv`).
    t.push((&[AntiAir, Figure], WAR, Seen, 27));
    t.push((&[AntiAir, Captain], WAR, Seen, 14));
    t
}

/// **Every cell is the original's but a plane's aboard**, whose arm ours has
/// not (parked 5675a): its cells are held as found, by name.
#[test]
fn a_unit_selection_s_cursor_over_an_object_is_the_original_s() {
    let Some((mut s, foe, _)) = mapped() else {
        return;
    };
    let capital = s.d.app.world.runner.sim().buildings[s.capital].pos;
    let (citizen, plane) = (s.placed[&CITIZEN], s.placed[&PLANE]);
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
    let home = sim::Pos::new(capital.x + 900, capital.y - 900);
    let mut setup = sim.setup();
    let at = |dx: i32, dy: i32| sim::Pos::new(capital.x + dx, capital.y + dy);
    let captain = setup.init_unit(0, (SOLDIER - UNIT0) as usize, home);
    let battery = setup.init_unit(0, (ANTI_AIR - UNIT0) as usize, home);
    let target = setup.init_build(1, (BARRACKS - BUILD0) as usize, at(0, 0), false);
    setup.activate(target, false, true);
    let airbase = setup.init_build(0, (0x1bf - BUILD0) as usize, at(-900, -900), false);
    setup.activate(airbase, false, true);
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
    sim.world.clear_seen();
    sim.tech[0].tech.fill(false);
    let flier = sim.unit_by_o(0, plane.o).expect("the stage's plane");
    sim.units[flier].on_map = false;
    sim.buildings[airbase].garrison = vec![flier];
    // The squad's second figure, or a second unit made one.
    let figure = (0..sim.units.len())
        .find(|&u| {
            u != captain
                && !sim.units[u].captain
                && sim.units[u].owner == 0
                && sim.units[u].ty == sim.units[captain].ty
        })
        .expect("a squad of more than one figure");
    let o = |s: &Stage, u: usize| ObjId {
        who: 0,
        o: s.d.app.world.runner.sim().units[u].index,
    };
    // A target on a forest is no melee asker's, so each spot is open ground:
    // one by the selection, one past any weapon's range of it.
    let world = &s.d.app.world.runner.sim().world;
    let open = |&(dx, dy): &(i32, i32)| {
        let mask = world.tile_mask(at(dx, dy).tile()) & sim::world::tile::SURFACE;
        mask != sim::world::tile::SURFACE_FOREST
    };
    let far = (0..40).map(|i| (20_000 + 192 * i, 900)).find(open);
    let spots = [(700, 900), far.expect("open ground")];
    assert!(open(&spots[0]));
    let mut parted = Vec::new();
    let (mut cells, rows) = (0, table());
    for &(sel, diplo, sight, want) in &rows {
        for spot in spots {
            for unit in [true, false] {
                let at = at(spot.0, spot.1);
                let selection = Vec::from_iter(sel.iter().map(|p| match p {
                    Captain => o(&s, captain),
                    Figure => o(&s, figure),
                    Citizen => citizen,
                    AntiAir => o(&s, battery),
                    Aboard => plane,
                }));
                let a = &mut s.d.app;
                let sim = a.world.runner.sim_mut_for_a_test();
                let f = sim.unit_by_o(1, foe.o).expect("the foe");
                // The one asked about stands at the spot, the other far off.
                let away = sim::Pos::new(capital.x - 9_000, capital.y);
                sim.units[f].pos = if unit { at } else { away };
                sim.buildings[target].pos = if unit { away } else { at };
                sim.buildings[target].z = sim.world.object_z(sim.buildings[target].pos.tile());
                let seen = u8::from(sight == Seen);
                sim.units[f].visible = sim.units[f].visible & !1 | seen;
                sim.buildings[target].ever_seen = 0;
                let v = &mut sim.buildings[target].visible;
                *v = *v & !1 | seen;
                for (a, b) in [(0, 1), (1, 0)] {
                    sim.leaders.at_war[a][b] = diplo == WAR;
                    sim.leaders.allied[a][b] = diplo == ALLIED;
                }
                a.input.building = false;
                a.input.selection = selection;
                a.input.picking = None;
                a.world.fog = (sight != Reveal).then_some(0);
                a.read_reveal();
                (a.camera.loc_x, a.camera.loc_y) = (at.x as f32, at.y as f32);
                let (x, y) = drawn(a, at);
                assert!((0..1920).contains(&x) && (0..1080).contains(&y), "{x},{y}");
                s.d.move_to(x, y);
                let got = s.d.app.pointer_number();
                cells += 1;
                if got != want {
                    parted.push((sel, diplo, sight, spot, unit, got, want));
                }
            }
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    println!("INPUT_CURSOR_UNITS {:?}", (cells - parted.len(), cells));
    let (aboard, others): (Vec<_>, Vec<_>) = parted.into_iter().partition(|p| p.0 == [Aboard]);
    assert!(
        others.is_empty(),
        "{} of {cells}:\n{others:#?}",
        others.len()
    );
    // As found: ours shows −1 for each, but where nothing is found.
    assert!(aboard.iter().all(|p| p.5 == -1), "{aboard:#?}");
    assert_eq!((cells - aboard.len(), cells), INPUT_CURSOR_UNITS);
}

/// The run's cells ours shows, of those asked: the twenty that part are a
/// plane's aboard.
const INPUT_CURSOR_UNITS: (usize, usize) = (140, 160);
