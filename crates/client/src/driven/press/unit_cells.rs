//! Item 5702 (`docs/CLIENT_INPUT.md` §32.16): the bar of a ship, a plane and
//! a Helicopter, against `UnitOut::make_options@00615fc0` run on six
//! packets' own units and on a transport with other passengers.
use super::*;
use frame::slots::Slot;

const SIZE: (i32, i32) = (1920, 1080);
const AIRBASE: i32 = 0x1bf;

/// One row of `unit_cells.tsv`.
struct Of {
    unit: &'static str,
    ty: i32,
    inside: bool,
    passenger: Option<i32>,
    cells: Vec<Slot>,
}

fn hex(s: &str) -> i32 {
    i32::from_str_radix(s.trim_start_matches("0x"), 16).expect("a type")
}

fn table() -> Vec<Of> {
    let slot = |c: &str| {
        let (what, at) = c.trim_end_matches(')').split_once('(').expect("a cell");
        let (option, ty) = what.split_once(':').unwrap_or((what, "-"));
        let (x, y) = at.split_once(',').expect("a grid");
        Slot {
            option: option.parse().expect("an option"),
            ty: if ty == "-" { -1 } else { hex(ty) },
            disable: 0,
            grid: (x.parse().unwrap(), y.parse().unwrap()),
        }
    };
    let row = |l: &'static str| {
        let c = Vec::from_iter(l.split('\t'));
        Of {
            unit: c[0],
            ty: hex(c[1]),
            inside: c[2] == "inside",
            passenger: (c[3] != "-").then(|| hex(c[3])),
            cells: c[4].split_whitespace().map(slot).collect(),
        }
    };
    let lines = include_str!("unit_cells.tsv").lines();
    lines.filter(|l| !l.starts_with('#')).map(row).collect()
}

/// The stage of the last age, every technology had.
fn modern() -> Option<Stage> {
    let mut s = stage(true)?;
    s.plant(AIRBASE);
    Some(s)
}

impl Stage {
    /// A unit of slot 0's stood as `of` has it, selected alone.
    fn pose(&mut self, ty: i32, inside: bool, passenger: Option<i32>) -> ObjId {
        let base = self.plain;
        let sim = self.d.app.world.runner.sim_mut_for_a_test();
        let at = sim.buildings[base].pos;
        let u = sim.init_unit(0, (ty - UNIT0) as usize, at);
        if inside {
            sim.units[u].on_map = false;
            sim.units[u].inside = Some(base);
            sim.buildings[base].garrison = vec![u];
        }
        if let Some(p) = passenger {
            let p = sim.init_unit(0, (p - UNIT0) as usize, at);
            sim.setup().board(p, u);
        }
        let id = ObjId {
            who: 0,
            o: sim.units[u].index,
        };
        self.select(Sel::Empty);
        self.d.app.input.selection = vec![id];
        id
    }

    fn bar(&self) -> Vec<Slot> {
        frame::laid_slots(&self.d.app.world, &self.d.app.input)
    }
}

/// **A ship's, a plane's and a Helicopter's cells are the original's**:
/// option, type, `disable`, cell and order of every row of `unit_cells.tsv`.
/// As found no unit of the sea or the air laid a cell: 0 of the 26 packets'
/// units that have some.
#[test]
fn a_ship_s_and_a_plane_s_cells_are_the_original_s() {
    let Some(mut s) = modern() else {
        return;
    };
    let (mut own, mut poked, mut bare) = ([0; 2], [0; 2], 0);
    let mut wrong = Vec::new();
    for of in table() {
        s.pose(of.ty, of.inside, of.passenger);
        let ours = s.bar();
        let same = ours == of.cells;
        if of.cells.is_empty() {
            bare += usize::from(same);
        } else {
            let n = if of.unit == "poked" {
                &mut poked
            } else {
                &mut own
            };
            n[0] += usize::from(same);
            n[1] += 1;
        }
        if !same {
            wrong.push(format!(
                "{} {:#x} {:?}: {ours:?}\n  not {:?}",
                of.unit, of.ty, of.passenger, of.cells
            ));
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    println!("UNIT_CELLS {own:?} {poked:?} {bare}");
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
    assert_eq!((own, poked, bare), UNIT_CELLS);
}

/// ([units whole, units] of the packets' own that have cells, the same of
/// the poked transport's, the missiles that lay none).
const UNIT_CELLS: ([usize; 2], [usize; 2], usize) = ([26, 26], [107, 107], 3);
