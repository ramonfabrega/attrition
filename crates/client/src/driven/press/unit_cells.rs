//! Item 5702 (`docs/CLIENT_INPUT.md` §32.16): the bar of a ship, a plane and
//! a Helicopter, against `UnitOut::make_options@00615fc0` run on six
//! packets' own units and on a transport with other passengers.
use super::*;
use frame::slots::Slot;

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
        // The packets' Fishing Boat is deployed at its fish.
        sim.units[u].combat.packed = false;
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

/// **What each cell's press does is the original's**, clicked through the
/// window (`item-5702/f7.tsv`: `Options::exec@0072c4b0` run on the packets'
/// units), but for the two laid and dead: `OPTION_DISEMBARK` and
/// `OPTION_TRANSFER`, whose picks are not built. Every cell has its picture
/// and its card's title.
#[test]
fn a_ship_s_and_a_plane_s_cells_act() {
    use input::*;
    let Some(mut s) = modern() else {
        return;
    };
    let art = s.d.app.world.frame_art.as_ref();
    let art = art.and_then(|a| a.slot_art.clone()).expect("the art");
    let mask = |mask, set| Some(Command::Unitmask { mask, set });
    let spell = |spell| {
        Some(Command::Spell {
            ox: -1,
            whom: -1,
            spell,
            x: 0,
            y: 0,
        })
    };
    let (mut acts, mut dead, mut wrong) = (0, 0, Vec::new());
    for (ty, inside, passenger) in [
        (0x14a, false, None),
        (0x13d, false, None),
        (CARRIER, false, Some(0x135)),
        (0x142, false, Some(CITIZEN)),
        (0x142, false, Some(SOLDIER)),
        (0x13f, false, Some(CITIZEN)),
        (0x130, false, None),
        (0x130, true, None),
        (0x136, false, None),
    ] {
        s.pose(ty, inside, passenger);
        for cell in s.cells() {
            let c = cell.slot;
            let what = format!("{ty:#x} {passenger:?}: {c:?}");
            if c.option == frame::slots::OPTION_DISBAND {
                continue;
            }
            assert!(art.picture(&c).is_some(), "{what}: a picture");
            assert!(
                c.ty >= 0 || crate::playfeel::option_title(c.option).is_some(),
                "{what}: a title"
            );
            let id = s.pose(ty, inside, passenger);
            // The click's own helper holds the selection; `CANCEL` drops it.
            if c.option == OPTION_CANCEL {
                let (x, y) = cell.rect.centre();
                s.d.click(MouseButton::Left, x, y);
                assert!(s.d.app.input.selection.is_empty(), "{what}");
                acts += 1;
                continue;
            }
            let got = s.click_at(cell.rect);
            let i = &s.d.app.input;
            let armed = (i.picking, i.garrisoning, i.page);
            let pick = |o| (None, (Some(o), false, None));
            let sends = |c| (c, (None, false, None));
            let want = match c.option {
                OPTION_BUILD..=OPTION_BUILD_WONDER => (None, (None, false, Some(c.option))),
                OPTION_REPAIR | OPTION_MOVE_TO | OPTION_ATTACK_TO | OPTION_AIRSTRIKE => {
                    pick(c.option)
                }
                OPTION_GARRISON => (None, (None, true, None)),
                OPTION_SPELL => sends(spell(c.ty)),
                OPTION_HALT => sends(Some(Command::Halt)),
                OPTION_TRANSPORT => sends(Some(Command::SetTransport { flag: 0 })),
                OPTION_AUTO_EXPLORE => sends(mask(0x100, -1)),
                frame::slots::OPTION_REPEAT => sends(mask(AIR_REPEAT_MASK, 1)),
                frame::slots::OPTION_RECALL | OPTION_RETURN => sends(Some(Command::Recall)),
                OPTION_DISEMBARK | OPTION_TRANSFER => {
                    dead += 1;
                    sends(None)
                }
                o => panic!("{what}: option {o}"),
            };
            acts += 1;
            if (got.clone(), armed) != want {
                wrong.push(format!("{what}: {got:?} {armed:?}, not {want:?}"));
            }
            if let Some(page) = armed.2 {
                // The page is a Citizen's on land, whole (`f5.txt`).
                let theirs = s.bar();
                s.select(Sel::Unit(CITIZEN));
                s.d.app.input.page = Some(page);
                assert_eq!(theirs, s.bar(), "{what}: the page");
                assert!(theirs.len() > 3, "{what}: the page");
                s.d.app.input.selection = vec![id];
                let of = |c: &hud::Cell| c.slot.ty >= 0 && c.slot.disable == 0;
                if let Some(b) = s.cells().into_iter().find(of) {
                    assert_eq!(s.click_at(b.rect), None, "{what}");
                    assert_eq!(s.d.app.input.placing, Some(b.slot.ty), "{what}");
                }
            }
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    println!("UNIT_CELLS_ACT {acts} {dead}");
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
    assert_eq!((acts, dead), UNIT_CELLS_ACT);
}

/// (cells pressed, those laid and dead).
const UNIT_CELLS_ACT: (usize, usize) = (50, 5);

/// **A loaded transport's `OPTION_TRANSPORT` greys under the leader's
/// military level**, whoever is aboard (`item-5702/f4.txt`: `leader_flags`
/// 0, `0x400`, `0x200` and `0x100` give 1, 1, 0 and 0).
#[test]
fn a_loaded_transport_s_cell_greys_by_the_leader_s_level() {
    let Some(mut s) = modern() else {
        return;
    };
    for passenger in [CITIZEN, SOLDIER] {
        for (bits, want) in [(0, 1), (0x400, 1), (0x200, 0), (0x100, 0)] {
            let sim = s.d.app.world.runner.sim_mut_for_a_test();
            let t = &mut sim.ai.transport[0];
            t.scout = bits & 0x400 != 0;
            t.military = bits & 0x200 != 0;
            t.civilian = bits & 0x100 != 0;
            s.pose(0x142, false, Some(passenger));
            let bar = s.bar();
            let cell = bar.iter().find(|c| c.option == input::OPTION_TRANSPORT);
            assert_eq!(
                cell.expect("laid").disable,
                want,
                "{passenger:#x} {bits:#x}"
            );
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
}
