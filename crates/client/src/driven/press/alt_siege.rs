//! Item 5569 (`docs/CLIENT_INPUT.md` §128.5): the alt right click's
//! `siege_attack` and J's `eject_all` on another slot's building, each
//! pressed through the window and held to the package the original writes on
//! run1164's packet, its objects named as the stage's; and what each does.
use super::map_pick::{drawn, expected_at, mapped, open_sight, select};
use super::six::bytes;
use super::*;
use crate::driven::orders::frames;
use winit::keyboard::ModifiersState as M;

/// Slot 0's Citizen 1's own position on run1164's packet, the stroke's end
/// `right_press.py` pokes.
const STROKE: (i32, i32) = (33128, 28296);

const SIEGE: &str = "000101580005010000000000000002000000";
const ATTACK_NEW: &str = "00010158000401000000000000000000000002000000";
const ATTACK_LAST: &str = "00010158000401000000000000000000000000000000";
const MOVE_NEW: &str = "00010158000768100000886e000000000000000000000102003200";
const MOVE_LAST: &str = "00010158000768100000886e000000000000000000000100003200";

/// **A right click with alt held, through the window**: the Artillery on
/// another slot's Citizen the reveal names, the seat's fog closed on it and
/// then open. The rows on the hidden one are the run's; those on the seen
/// one are its rows on 0/5, whose `ox` is written 1 here.
#[test]
fn an_alt_right_click_sends_the_original_s_siege_attack() {
    let Some((mut s, foe, _)) = mapped() else {
        return;
    };
    let alt = M::ALT;
    let rows = [
        ("alt", alt, 0, SIEGE, SIEGE),
        ("shift alt", alt | M::SHIFT, 0, MOVE_LAST, ATTACK_LAST),
        ("ctrl alt", alt | M::CONTROL, 0, MOVE_NEW, MOVE_NEW),
        ("alt, 0x400", alt, 0x400, MOVE_NEW, ATTACK_NEW),
        ("no key", M::empty(), 0, MOVE_NEW, ATTACK_NEW),
    ];
    let mut wrong = Vec::new();
    let fresh = s.d.app.input.prefs.prefs;
    for seen in [false, true] {
        if seen {
            open_sight(&mut s, foe);
        }
        for (name, mods, prefs, hidden, open) in rows {
            let names = select(&mut s, 88, foe);
            s.d.app.input.prefs.prefs = fresh | prefs;
            let pos = {
                let sim = s.d.app.world.runner.sim();
                sim.units[sim.unit_by_o(foe.who, foe.o).expect("the foe")].pos
            };
            let (x, y) = drawn(&s.d.app, pos);
            s.d.app.deliver(Delivered::Modifiers(mods));
            let n = s.d.app.minted.len();
            s.d.click(MouseButton::Right, x, y);
            s.d.app.deliver(Delivered::Modifiers(M::empty()));
            let got: Vec<_> = s.d.app.minted[n..].iter().map(|o| o.2.clone()).collect();
            // The run's stroke in the place of ours' ground point.
            let at = got.iter().flatten().find_map(|c| match c {
                Command::MoveTo { to_x, to_y, .. } => Some((*to_x, *to_y)),
                _ => None,
            });
            let hex = if seen { open } else { hidden };
            let run = match rondata::commands::decode(&bytes(hex))
                .expect("a package")
                .last()
            {
                Some(Command::MoveTo { to_x, to_y, .. }) => (*to_x, *to_y),
                _ => STROKE,
            };
            let mut want = expected_at(hex, &names, run, at.unwrap_or(run));
            // The formation is the press's own (§82), the packet's 0 and 50.
            for (g, w) in got.iter().flatten().zip(want.iter_mut().flatten()) {
                if let (
                    Command::MoveTo { form, width, .. },
                    Command::MoveTo {
                        form: f, width: w, ..
                    },
                ) = (g, w)
                {
                    (*f, *w) = (*form, *width);
                }
            }
            if got != want {
                wrong.push(format!("{name}, seen {seen}: {got:?}, not {want:?}"));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    assert!(
        wrong.is_empty(),
        "{} of 10:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// J on slot 1's building 2000 with slot 0's unit inside, the run's
/// (`pass-1235/reader-e/garrison_j2.py`).
const FOREIGN: &str = "000101d0071a0000000000000000d007000001000000";

/// **J on another slot's building**: a package with one's own unit inside
/// exactly one such building, and none on an empty one, on two, under shift
/// or in a decided game. The stream drops it: the unit stays inside.
#[test]
fn j_on_another_slot_s_building_names_it_and_orders_nothing() {
    let Some(mut s) = stage(true) else {
        return;
    };
    let citizen = s.placed[&CITIZEN];
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
    let theirs = |b: &sim::Building| b.owner == 1 && b.alive;
    let first = sim.buildings.iter().position(theirs).expect("slot 1's");
    let second = sim.add_building(1, sim.buildings[first].pos, 0);
    sim.buildings[second].active = true;
    let u = sim.unit_by_o(citizen.who, citizen.o).expect("a Citizen");
    let id = |sim: &sim::Sim, b: usize| ObjId {
        who: 1,
        o: sim.buildings[b].index,
    };
    let (one, two) = (id(sim, first), id(sim, second));
    let j = 0x4a;
    let shift = j | crate::wholekey::SHIFT;
    let rows = [
        ("empty", false, vec![one], j, false, ""),
        ("held", true, vec![one], j, false, FOREIGN),
        ("held, shift", true, vec![one], shift, false, ""),
        ("held, decided", true, vec![one], j, true, ""),
        ("two, one held", true, vec![one, two], j, false, ""),
    ];
    let base = Needs {
        sel: Sel::Empty,
        page: None,
        armed: false,
        upgrade: None,
        learned: true,
    };
    let mut wrong = Vec::new();
    for (name, inside, held, key, decided, hex) in rows {
        s.set(&base, decided);
        let sim = s.d.app.world.runner.sim_mut_for_a_test();
        if inside && sim.units[u].inside.is_none() {
            sim.go_inside(u, first);
        }
        s.d.app.input.building = true;
        s.d.app.input.selection = held;
        s.d.app.input.sent = Default::default();
        let n = s.d.app.minted.len();
        s.press(key);
        let got: Vec<_> = s.d.app.minted[n..]
            .iter()
            .map(|o| rondata::commands::encode(&o.2))
            .collect();
        let mut want = bytes(hex);
        if !want.is_empty() {
            want[3..5].copy_from_slice(&one.o.to_le_bytes());
            want[14..18].copy_from_slice(&i32::from(one.o).to_le_bytes());
        }
        if got.concat() != want {
            wrong.push(format!("{name}: {got:x?}, not {want:x?}"));
        }
    }
    let base = Needs { ..base };
    s.set(&base, false);
    frames(&mut s.d, 20);
    let inside = s.d.app.world.runner.sim().units[u].inside;
    let _ = std::fs::remove_dir_all(&s.saves);
    assert!(
        wrong.is_empty(),
        "{} of 5:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
    assert_eq!(inside, Some(first), "the handler drops the order");
}

/// **A `siege_attack` on a closed slot does nothing**
/// (`CommandPackage::process_siege_attack@00949ae0` :45-:47, run by
/// `tools/recomp/siege_attack.py`): the engine and its escort keep no
/// order, where the open slot gives each one.
#[test]
fn a_siege_attack_on_a_closed_slot_orders_nothing() {
    let mut told = Vec::new();
    for open in [true, false] {
        let Some(mut s) = stage(true) else {
            return;
        };
        let (engine, escort) = (s.placed[&CATAPULT], s.placed[&SOLDIER]);
        let sim = s.d.app.world.runner.sim_mut_for_a_test();
        let foe = sim.units.iter().position(|u| u.owner == 1 && u.alive());
        let foe = foe.expect("a unit of the start's");
        let ox = i32::from(sim.units[foe].index);
        if !open {
            sim.units[foe].health = 0;
        }
        let group = Command::Group {
            who: 0,
            objects: vec![engine.o, escort.o],
        };
        let order = Command::SiegeAttack {
            ox,
            whom: 1,
            queued: 2,
        };
        let frame = s.d.app.world.runner.frame() as i32;
        s.d.app.issue_minted((frame, 0, vec![group, order]));
        let mut kinds = [const { Vec::new() }; 2];
        for _ in 0..8 {
            frames(&mut s.d, 1);
            let sim = s.d.app.world.runner.sim();
            for (k, id) in kinds.iter_mut().zip([engine, escort]) {
                let u = sim.unit_by_o(0, id.o).expect("a member");
                k.extend(sim.units[u].orders.iter().map(|o| o.index()));
            }
        }
        let _ = std::fs::remove_dir_all(&s.saves);
        println!("open {open}: {kinds:?}");
        told.push(kinds.map(|k| !k.is_empty()));
    }
    assert_eq!(
        told,
        [[true, true], [false, false]],
        "(engine, escort) ordered"
    );
}
